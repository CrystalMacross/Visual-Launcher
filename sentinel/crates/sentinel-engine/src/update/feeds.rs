//! Externe Hash-Feeds (z. B. abuse.ch MalwareBazaar): öffentliche Listen bekannter Schadsoftware.
//!
//! Anders als Update-Pakete sind diese Listen **nicht signiert** – die Integrität stützt sich allein
//! auf TLS. Darum gilt:
//!
//! * nur Hash-Listen: keine Regeln, keine Freigaben (ein Feed kann also nichts „weißwaschen“)
//! * nichts ist vorbelegt – ein Feed wird nur auf ausdrücklichen Wunsch hinzugefügt
//! * Treffer heißen `Feed.<Name>`; Fehlalarme lassen sich wie immer als Ausnahme freigeben
//! * eine Antwort ohne einen einzigen gültigen Hash (Fehlerseite, Anmeldeseite) ersetzt nie die
//!   bisherige Liste
//!
//! Die bereinigte Liste liegt als `feed/external/<id>.hashes`; Zustand (ETag, Zeitpunkte, Fehler) in
//! `feed/external.json`. Bedingte Anfragen (`If-None-Match`/`If-Modified-Since`) sparen Bandbreite.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use serde::{Deserialize, Serialize};

use super::error::{UpdateError, UpdateResult};
use super::source::{Opened, check_url, http_agent, read_limited};
use super::store::FeedStore;
use crate::journal::now_ts;
use crate::paths::{DataPaths, write_atomic};
use crate::signatures::normalize_hash_list;
use crate::types::Category;

/// So viel darf ein Feed herunterladen (gepackt) bzw. als Text umfassen (entpackt).
const MAX_DOWNLOAD: u64 = 128 << 20;
const MAX_TEXT: u64 = 256 << 20;
const MAX_SECRET_LEN: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FeedConfig {
    /// Kurzname für Dateien (`a–z`, `0–9`, `-`).
    pub id: String,
    /// Anzeigename; Treffer heißen `Feed.<Name>`.
    pub name: String,
    pub url: String,
    pub enabled: bool,
    pub category: Category,
    /// HTTP-Header für einen API-Schlüssel (z. B. `Auth-Key`); leer = keiner. Der Schlüssel selbst
    /// liegt nie in der Konfiguration, sondern in einer eigenen Datei (siehe [`set_secret`]).
    pub auth_header: String,
}

impl Default for FeedConfig {
    fn default() -> Self {
        FeedConfig {
            id: String::new(),
            name: String::new(),
            url: String::new(),
            enabled: true,
            category: Category::Trojan,
            auth_header: String::new(),
        }
    }
}

impl FeedConfig {
    /// Voreinstellung für die frei verfügbare Liste der letzten Einreichungen bei abuse.ch.
    /// Der Dienst verlangt je nach Zeitpunkt einen kostenlosen API-Schlüssel (`Auth-Key`).
    pub fn malwarebazaar() -> FeedConfig {
        FeedConfig {
            id: "malwarebazaar".into(),
            name: "MalwareBazaar".into(),
            url: "https://bazaar.abuse.ch/export/txt/sha256/recent/".into(),
            enabled: true,
            category: Category::Trojan,
            auth_header: "Auth-Key".into(),
        }
    }

    /// Eigener Feed; die Kennung wird aus dem Namen abgeleitet.
    pub fn custom(name: &str, url: &str) -> FeedConfig {
        FeedConfig { id: slug(name), name: name.trim().to_string(), url: url.trim().to_string(), ..FeedConfig::default() }
    }

    pub fn validate(&self) -> UpdateResult<()> {
        let bad = |m: &str| Err(UpdateError::Other(format!("Feed „{}“: {m}", self.name)));
        if self.id.is_empty()
            || self.id.len() > 32
            || !self.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            || self.id.starts_with('-')
        {
            return bad("ungültige Kennung (erlaubt: a–z, 0–9, Bindestrich)");
        }
        if self.name.trim().is_empty() || self.name.len() > 64 || self.name.chars().any(char::is_control) {
            return bad("ungültiger Name");
        }
        if self.url.len() > 512 || self.url.chars().any(|c| c.is_control() || c == ' ') {
            return bad("ungültige Adresse");
        }
        let https_only = check_url(&self.url)?;
        let _ = https_only;
        if self.url.split("://").nth(1).and_then(|r| r.split('/').next()).is_some_and(|authority| authority.contains('@')) {
            return bad("Zugangsdaten in der Adresse sind nicht erlaubt");
        }
        if !self.auth_header.is_empty() && (self.auth_header.len() > 40 || !self.auth_header.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        {
            return bad("ungültiger Header-Name");
        }
        Ok(())
    }

    /// Name der Treffer, z. B. `Feed.MalwareBazaar`.
    pub fn detection_name(&self) -> String {
        let cleaned: String =
            self.name.trim().chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' }).collect();
        format!("Feed.{}", cleaned.trim_matches('_'))
    }
}

/// `"Mein Feed!"` → `"mein-feed"`
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_matches('-');
    if out.is_empty() { "feed".to_string() } else { out.chars().take(32).collect() }
}

/// Zustand eines Feeds (`feed/external.json`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FeedMeta {
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub last_attempt: Option<i64>,
    /// Letzte erfolgreiche Verbindung (auch „nicht verändert“).
    pub last_check: Option<i64>,
    /// Letzter Zeitpunkt mit neuen Daten.
    pub last_update: Option<i64>,
    pub hashes: usize,
    pub bytes: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FeedOutcome {
    NotModified,
    Updated { hashes: usize, bytes: u64 },
}

fn meta_file(paths: &DataPaths) -> PathBuf {
    FeedStore::new(paths).dir().join("external.json")
}

pub fn load_meta(paths: &DataPaths) -> BTreeMap<String, FeedMeta> {
    std::fs::read(meta_file(paths)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn save_meta(paths: &DataPaths, all: &BTreeMap<String, FeedMeta>) {
    let path = meta_file(paths);
    match serde_json::to_vec_pretty(all) {
        Ok(json) => {
            if let Err(e) = write_atomic(&path, &json) {
                log::warn!("Feed-Zustand konnte nicht gespeichert werden: {e}");
            }
        }
        Err(e) => log::warn!("Feed-Zustand konnte nicht gespeichert werden: {e}"),
    }
}

fn list_path(paths: &DataPaths, id: &str) -> PathBuf {
    FeedStore::new(paths).external_dir().join(format!("{id}.hashes"))
}

fn secret_path(paths: &DataPaths, id: &str) -> PathBuf {
    FeedStore::new(paths).dir().join("secrets").join(format!("{id}.key"))
}

pub fn has_secret(paths: &DataPaths, id: &str) -> bool {
    secret_path(paths, id).is_file()
}

/// Speichert den API-Schlüssel eines Feeds (nur für den Besitzer lesbar).
pub fn set_secret(paths: &DataPaths, id: &str, value: &str) -> UpdateResult<()> {
    let value = value.trim();
    if value.is_empty() || value.len() > MAX_SECRET_LEN || !value.bytes().all(|b| (0x21..=0x7e).contains(&b)) {
        return Err(UpdateError::Other("Ungültiger API-Schlüssel (nur sichtbare ASCII-Zeichen, höchstens 256)".into()));
    }
    let path = secret_path(paths, id);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| UpdateError::io(parent, e))?;
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    use std::io::Write;
    options.open(&path).and_then(|mut f| f.write_all(value.as_bytes())).map_err(|e| UpdateError::io(&path, e))
}

pub fn clear_secret(paths: &DataPaths, id: &str) {
    let _ = std::fs::remove_file(secret_path(paths, id));
}

/// Entfernt Liste, Zustand und Schlüssel eines Feeds.
pub fn remove_data(paths: &DataPaths, id: &str) {
    let _ = std::fs::remove_file(list_path(paths, id));
    clear_secret(paths, id);
    let mut meta = load_meta(paths);
    if meta.remove(id).is_some() {
        save_meta(paths, &meta);
    }
}

/// Lädt einen Feed neu (bedingte Anfrage, außer bei `force`). Fehler werden im Zustand vermerkt,
/// die bisherige Liste bleibt dann erhalten.
pub fn refresh(paths: &DataPaths, feed: &FeedConfig, force: bool, cancel: &AtomicBool) -> UpdateResult<FeedOutcome> {
    feed.validate()?;
    if cancel.load(std::sync::atomic::Ordering::Relaxed) {
        return Err(UpdateError::Cancelled);
    }
    let store = FeedStore::new(paths);
    let _lock = store.lock()?;
    let now = now_ts();
    let mut all = load_meta(paths);
    let previous = all.get(&feed.id).cloned().unwrap_or_default();
    let result = fetch(paths, feed, &previous, force, cancel);

    let meta = all.entry(feed.id.clone()).or_default();
    meta.last_attempt = Some(now);
    match &result {
        Ok(Fetched::NotModified) => {
            meta.last_check = Some(now);
            meta.error = None;
        }
        Ok(Fetched::New { etag, last_modified, hashes, bytes }) => {
            meta.last_check = Some(now);
            meta.last_update = Some(now);
            meta.etag = etag.clone();
            meta.last_modified = last_modified.clone();
            meta.hashes = *hashes;
            meta.bytes = *bytes;
            meta.error = None;
        }
        Err(UpdateError::Cancelled) => {}
        Err(e) => meta.error = Some(e.to_string()),
    }
    save_meta(paths, &all);
    result.map(|f| match f {
        Fetched::NotModified => FeedOutcome::NotModified,
        Fetched::New { hashes, bytes, .. } => FeedOutcome::Updated { hashes, bytes },
    })
}

enum Fetched {
    NotModified,
    New { etag: Option<String>, last_modified: Option<String>, hashes: usize, bytes: u64 },
}

fn fetch(paths: &DataPaths, feed: &FeedConfig, previous: &FeedMeta, force: bool, cancel: &AtomicBool) -> UpdateResult<Fetched> {
    let https_only = check_url(&feed.url)?;
    let agent = http_agent(https_only);
    let mut request = agent.get(&feed.url);
    let have_list = list_path(paths, &feed.id).is_file();
    if have_list && !force {
        if let Some(etag) = &previous.etag {
            request = request.header("If-None-Match", etag);
        }
        if let Some(modified) = &previous.last_modified {
            request = request.header("If-Modified-Since", modified);
        }
    }
    if !feed.auth_header.is_empty()
        && let Ok(secret) = std::fs::read_to_string(secret_path(paths, &feed.id))
    {
        request = request.header(&feed.auth_header, secret.trim());
    }
    let response = request.call().map_err(|e| UpdateError::Source(format!("{}: {e}", feed.name)))?;
    let status = response.status().as_u16();
    match status {
        304 if have_list => return Ok(Fetched::NotModified),
        200 => {}
        401 | 403 => {
            return Err(UpdateError::Source(format!(
                "{}: Zugriff verweigert (HTTP {status}) – der Dienst verlangt vermutlich einen API-Schlüssel. Schlüssel hinterlegen und erneut versuchen.",
                feed.name
            )));
        }
        other => return Err(UpdateError::Source(format!("{}: HTTP {other}", feed.name))),
    }
    let header = |name: &str| response.headers().get(name).and_then(|v| v.to_str().ok()).map(str::to_string);
    let (etag, last_modified) = (header("etag"), header("last-modified"));
    let len = response.body().content_length();
    let downloaded = read_limited(Opened { reader: Box::new(response.into_body().into_reader()), len }, MAX_DOWNLOAD, &feed.name, cancel)?;

    let text = decode_feed(&downloaded, MAX_TEXT, &feed.name)?;
    let (normalized, count) = normalize_hash_list(&text, &feed.detection_name(), feed.category);
    if count == 0 {
        return Err(UpdateError::Other(format!(
            "{}: Die Antwort enthält keine gültigen SHA-256-Hashes (Fehler- oder Anmeldeseite?) – die bisherige Liste bleibt erhalten",
            feed.name
        )));
    }
    let path = list_path(paths, &feed.id);
    write_atomic(&path, normalized.as_bytes()).map_err(|e| UpdateError::io(&path, e))?;
    Ok(Fetched::New { etag, last_modified, hashes: count, bytes: downloaded.len() as u64 })
}

/// Macht aus der Antwort einen Text: reiner Text, gzip oder ZIP (alle Textdateien darin).
/// `max_text` begrenzt die entpackte Größe.
pub fn decode_feed(bytes: &[u8], max_text: u64, what: &str) -> UpdateResult<String> {
    let too_large = || UpdateError::TooLarge(what.to_string());
    let read_all = |reader: &mut dyn Read, budget: u64| -> UpdateResult<Vec<u8>> {
        let mut out = Vec::new();
        reader.take(budget + 1).read_to_end(&mut out).map_err(|e| UpdateError::Other(format!("{what}: Entpacken fehlgeschlagen: {e}")))?;
        if out.len() as u64 > budget { Err(too_large()) } else { Ok(out) }
    };
    let raw = if bytes.starts_with(&[0x1f, 0x8b]) {
        read_all(&mut flate2::read::GzDecoder::new(bytes), max_text)?
    } else if bytes.starts_with(b"PK\x03\x04") {
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| UpdateError::Other(format!("{what}: ungültiges ZIP: {e}")))?;
        if zip.len() > 16 {
            return Err(UpdateError::Other(format!("{what}: ZIP enthält zu viele Dateien")));
        }
        let mut out = Vec::new();
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).map_err(|e| UpdateError::Other(format!("{what}: ZIP-Eintrag unlesbar: {e}")))?;
            if entry.is_dir() {
                continue;
            }
            let name = entry.name().map(|n| n.to_ascii_lowercase()).unwrap_or_default();
            if !(name.ends_with(".txt") || name.ends_with(".csv") || name.ends_with(".hashes") || name.ends_with(".list")) {
                continue;
            }
            let budget = max_text.saturating_sub(out.len() as u64);
            out.extend_from_slice(&read_all(&mut entry, budget)?);
            out.push(b'\n');
        }
        out
    } else {
        if bytes.len() as u64 > max_text {
            return Err(too_large());
        }
        bytes.to_vec()
    };
    Ok(String::from_utf8_lossy(&raw).into_owned())
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::sync::atomic::Ordering;
    use std::sync::{Arc, Mutex};

    use super::super::source::testserver::{Reply, TestServer};
    use super::*;
    use crate::hashing;
    use crate::signatures::SignatureDb;

    fn no_cancel() -> AtomicBool {
        AtomicBool::new(false)
    }

    fn list(seed: &str, n: usize) -> String {
        let mut s = String::from("#####\n# MalwareBazaar recent additions\n# Generated at 2026-12-15 12:00:00 UTC\n#####\n");
        for i in 0..n {
            s.push_str(&hashing::to_hex(&hashing::sha256(format!("{seed}-{i}").as_bytes())));
            s.push('\n');
        }
        s
    }

    fn feed_for(server: &TestServer) -> FeedConfig {
        FeedConfig {
            id: "test".into(),
            name: "Test Feed".into(),
            url: format!("{}/recent/", server.base),
            auth_header: "Auth-Key".into(),
            ..FeedConfig::default()
        }
    }

    fn paths() -> (tempfile::TempDir, DataPaths) {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path().join("data"));
        (dir, paths)
    }

    #[test]
    fn config_validation_and_names() {
        assert!(FeedConfig::malwarebazaar().validate().is_ok());
        let ok = FeedConfig::custom("Mein Feed!", "https://example.org/liste.txt");
        assert_eq!(ok.id, "mein-feed");
        assert!(ok.validate().is_ok());
        assert_eq!(ok.detection_name(), "Feed.Mein_Feed");
        assert_eq!(FeedConfig::malwarebazaar().detection_name(), "Feed.MalwareBazaar");
        let bad = |f: FeedConfig| f.validate().is_err();
        assert!(bad(FeedConfig::custom("x", "http://example.org/liste.txt")), "HTTP nur lokal");
        assert!(bad(FeedConfig::custom("x", "https://user:pw@example.org/liste.txt")), "Zugangsdaten in der URL");
        assert!(bad(FeedConfig::custom("x", "ftp://example.org/x")));
        assert!(bad(FeedConfig { id: "../x".into(), ..ok.clone() }));
        assert!(bad(FeedConfig { auth_header: "X\r\nEvil: 1".into(), ..ok.clone() }));
        assert!(bad(FeedConfig { name: "  ".into(), ..ok.clone() }));
        assert!(FeedConfig::custom("lokal", "http://127.0.0.1:8080/x.txt").validate().is_ok());
        assert_eq!(slug("  Ärger & Co. "), "rger-co");
        assert_eq!(slug("!!!"), "feed");
    }

    #[test]
    fn download_normalize_and_use_in_the_database() {
        let body = list("m", 25);
        let server = TestServer::start(move |_| Reply::ok(body.clone()).header("ETag", "\"v1\""));
        let (_dir, paths) = paths();
        let feed = feed_for(&server);
        assert_eq!(refresh(&paths, &feed, false, &no_cancel()).unwrap(), FeedOutcome::Updated { hashes: 25, bytes: list("m", 25).len() as u64 });
        let text = std::fs::read_to_string(list_path(&paths, "test")).unwrap();
        assert!(text.starts_with("# name: Feed.Test_Feed\n# category: trojan\n"));
        let meta = load_meta(&paths);
        assert_eq!(meta["test"].hashes, 25);
        assert_eq!(meta["test"].etag.as_deref(), Some("\"v1\""));
        assert!(meta["test"].error.is_none() && meta["test"].last_update.is_some());

        let db = SignatureDb::load_for(&paths);
        let hit = db.lookup_hash(&hashing::sha256(b"m-3")).expect("Hash aus dem Feed");
        assert_eq!(&*hit.name, "Feed.Test_Feed");
        assert!(db.lookup_hash(&hashing::sha256(b"x-3")).is_none());
        let src = db.info().sources.iter().find(|s| s.origin == crate::signatures::Origin::External).expect("externe Quelle");
        assert_eq!(src.hashes, 25);
        assert!(db.info().feed.is_none(), "kein signiertes Paket");
    }

    #[test]
    fn conditional_requests_save_the_download() {
        type Seen = (Option<String>, Option<String>, Option<String>);
        let seen: Arc<Mutex<Vec<Seen>>> = Arc::default();
        let seen2 = seen.clone();
        let body = list("c", 5);
        let server = TestServer::start(move |req| {
            seen2.lock().unwrap().push((
                req.headers.get("if-none-match").cloned(),
                req.headers.get("if-modified-since").cloned(),
                req.headers.get("auth-key").cloned(),
            ));
            if req.headers.get("if-none-match").map(String::as_str) == Some("\"abc\"") {
                Reply::status(304)
            } else {
                Reply::ok(body.clone()).header("ETag", "\"abc\"").header("Last-Modified", "Tue, 15 Dec 2026 12:00:00 GMT")
            }
        });
        let (_dir, paths) = paths();
        let feed = feed_for(&server);
        assert!(matches!(refresh(&paths, &feed, false, &no_cancel()), Ok(FeedOutcome::Updated { hashes: 5, .. })));
        assert_eq!(refresh(&paths, &feed, false, &no_cancel()).unwrap(), FeedOutcome::NotModified);
        // erzwingen lädt trotzdem neu
        assert!(matches!(refresh(&paths, &feed, true, &no_cancel()), Ok(FeedOutcome::Updated { .. })));
        let seen = seen.lock().unwrap();
        assert_eq!(seen[0], (None, None, None));
        assert_eq!(seen[1].0.as_deref(), Some("\"abc\""));
        assert_eq!(seen[1].1.as_deref(), Some("Tue, 15 Dec 2026 12:00:00 GMT"));
        assert_eq!(seen[2].0, None, "force sendet keine Bedingung");
        assert_eq!(server.hits.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn api_key_is_sent_only_when_stored_and_validated() {
        let seen: Arc<Mutex<Vec<Option<String>>>> = Arc::default();
        let seen2 = seen.clone();
        let body = list("k", 3);
        let server = TestServer::start(move |req| {
            let key = req.headers.get("auth-key").cloned();
            seen2.lock().unwrap().push(key.clone());
            if key.as_deref() == Some("geheim-123") { Reply::ok(body.clone()) } else { Reply::status(401) }
        });
        let (_dir, paths) = paths();
        let feed = feed_for(&server);
        let err = refresh(&paths, &feed, false, &no_cancel()).unwrap_err().to_string();
        assert!(err.contains("API-Schlüssel"), "{err}");
        assert!(load_meta(&paths)["test"].error.as_deref().unwrap().contains("API-Schlüssel"));

        for bad in ["", "mit Leerzeichen", "zeile\nzwei", "tab\tulator", &"x".repeat(300), "ümlaut"] {
            assert!(set_secret(&paths, "test", bad).is_err(), "{bad:?}");
        }
        assert!(!has_secret(&paths, "test"));
        set_secret(&paths, "test", "geheim-123").unwrap();
        assert!(has_secret(&paths, "test"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(secret_path(&paths, "test")).unwrap().permissions().mode() & 0o777, 0o600);
        }
        assert!(matches!(refresh(&paths, &feed, false, &no_cancel()), Ok(FeedOutcome::Updated { hashes: 3, .. })));
        assert_eq!(seen.lock().unwrap().last().unwrap().as_deref(), Some("geheim-123"));
        assert!(load_meta(&paths)["test"].error.is_none(), "Erfolg löscht den Fehler");

        // Der Schlüssel steht nicht in der Liste und wird beim Entfernen gelöscht.
        assert!(!std::fs::read_to_string(list_path(&paths, "test")).unwrap().contains("geheim"));
        remove_data(&paths, "test");
        assert!(!has_secret(&paths, "test") && !list_path(&paths, "test").exists() && load_meta(&paths).is_empty());
    }

    #[test]
    fn garbage_never_replaces_a_good_list() {
        let good = list("g", 8);
        let calls = Arc::new(Mutex::new(0));
        let calls2 = calls.clone();
        let server = TestServer::start(move |_| {
            let mut n = calls2.lock().unwrap();
            *n += 1;
            match *n {
                1 => Reply::ok(good.clone()),
                2 => Reply::ok("<html><body>Bitte anmelden</body></html>"),
                3 => Reply::status(500),
                _ => Reply::ok("# nur Kommentare\n"),
            }
        });
        let (_dir, paths) = paths();
        let feed = feed_for(&server);
        assert!(refresh(&paths, &feed, true, &no_cancel()).is_ok());
        let before = std::fs::read(list_path(&paths, "test")).unwrap();
        for _ in 0..3 {
            assert!(refresh(&paths, &feed, true, &no_cancel()).is_err());
            assert_eq!(std::fs::read(list_path(&paths, "test")).unwrap(), before, "Liste muss unverändert bleiben");
        }
        let meta = &load_meta(&paths)["test"];
        assert_eq!(meta.hashes, 8, "Zähler zeigt weiter die brauchbare Liste");
        assert!(meta.error.is_some());
    }

    #[test]
    fn gzip_and_zip_responses_are_unpacked() {
        let text = list("z", 12);
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(text.as_bytes()).unwrap();
        let gz = gz.finish().unwrap();

        let mut zip_bytes = Vec::new();
        {
            let mut zip = zip::ZipWriter::new(std::io::Cursor::new(&mut zip_bytes));
            let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            zip.start_file("full_sha256.txt", options).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
            zip.start_file("README.md", options).unwrap();
            zip.write_all(b"hallo").unwrap();
            zip.finish().unwrap();
        }
        for (label, body) in [("gzip", gz), ("zip", zip_bytes)] {
            let server = TestServer::start({
                let body = body.clone();
                move |_| Reply::ok(body.clone())
            });
            let (_dir, paths) = paths();
            let outcome = refresh(&paths, &feed_for(&server), false, &no_cancel()).unwrap();
            assert!(matches!(outcome, FeedOutcome::Updated { hashes: 12, .. }), "{label}: {outcome:?}");
        }
    }

    #[test]
    fn decode_limits() {
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
        gz.write_all(&vec![b'a'; 5 << 20]).unwrap();
        let gz = gz.finish().unwrap();
        assert!(matches!(decode_feed(&gz, 1 << 20, "x"), Err(UpdateError::TooLarge(_))), "gzip-Bombe");
        assert!(decode_feed(&vec![b'a'; 2000], 1000, "x").is_err(), "reiner Text über der Grenze");
        assert!(decode_feed(b"PK\x03\x04kaputt", 1000, "x").is_err());
        assert_eq!(decode_feed(b"hallo", 1000, "x").unwrap(), "hallo");
    }

    #[test]
    fn cancel_and_foreign_http_are_refused() {
        let server = TestServer::start(|_| Reply::ok("x"));
        let (_dir, paths) = paths();
        let feed = feed_for(&server);
        assert!(matches!(refresh(&paths, &feed, false, &AtomicBool::new(true)), Err(UpdateError::Cancelled)));
        assert!(load_meta(&paths).get("test").is_none_or(|m| m.error.is_none()), "Abbruch ist kein Fehler");
        let foreign = FeedConfig { url: "http://example.org/x.txt".into(), ..feed };
        assert!(refresh(&paths, &foreign, false, &no_cancel()).is_err());
        assert_eq!(server.hits.load(Ordering::SeqCst), 0, "ohne Abbruch-Prüfung vor dem Netzzugriff würde der Server kontaktiert");
    }
}
