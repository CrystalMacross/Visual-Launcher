//! Update-Quellen: ein Ordner (USB-Stick, Netzlaufwerk, lokaler Spiegel) oder ein HTTPS-Server.
//!
//! Beide liefern nur Bytes. Vertrauen entsteht erst durch die Signatur des Manifests und die
//! Prüfsummen darin – eine Quelle kann also weder Dateien unterschieben noch Rückstufungen
//! erzwingen, höchstens Updates verweigern.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use sha2::{Digest, Sha256};

use super::error::{UpdateError, UpdateResult};
use super::manifest::{MANIFEST_FILE, SIGNATURE_FILE, is_safe_name};
use crate::hashing::Sha256Bytes;

/// Eine geöffnete Datei der Quelle.
pub struct Opened {
    pub reader: Box<dyn Read + Send>,
    /// Größe laut Quelle, falls bekannt (nur zur Anzeige und für frühes Abbrechen).
    pub len: Option<u64>,
}

pub trait Source: Send + Sync {
    /// Kurzbeschreibung für Anzeige und Protokoll.
    fn describe(&self) -> String;
    fn open(&self, rel: &str) -> UpdateResult<Opened>;
}

/// Erlaubte Pfade innerhalb einer Quelle: die zwei Manifest-Dateien und sichere Dateinamen
/// (optional mit `.gz`). Schützt vor `..`-Tricks, falls ein Manifest manipuliert wäre.
fn is_valid_remote_path(rel: &str) -> bool {
    rel == MANIFEST_FILE || rel == SIGNATURE_FILE || is_safe_name(rel.strip_suffix(".gz").unwrap_or(rel))
}

// ─── Ordner ──────────────────────────────────────────────────────────────────

pub struct DirSource {
    root: PathBuf,
}

impl DirSource {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        DirSource { root: root.into() }
    }
}

impl Source for DirSource {
    fn describe(&self) -> String {
        self.root.display().to_string()
    }

    fn open(&self, rel: &str) -> UpdateResult<Opened> {
        if !is_valid_remote_path(rel) {
            return Err(UpdateError::Source(format!("unzulässiger Pfad „{rel}“")));
        }
        let path = self.root.join(rel);
        let file = std::fs::File::open(&path).map_err(|e| UpdateError::Source(format!("{}: {e}", path.display())))?;
        let len = file.metadata().ok().map(|m| m.len());
        Ok(Opened { reader: Box::new(file), len })
    }
}

// ─── HTTP(S) ─────────────────────────────────────────────────────────────────

pub struct HttpSource {
    base: String,
    agent: ureq::Agent,
}

impl HttpSource {
    pub fn new(base_url: &str) -> UpdateResult<Self> {
        let https_only = check_url(base_url)?;
        let mut base = base_url.trim().to_string();
        if !base.ends_with('/') {
            base.push('/');
        }
        Ok(HttpSource { base, agent: http_agent(https_only) })
    }
}

impl Source for HttpSource {
    fn describe(&self) -> String {
        self.base.trim_end_matches('/').to_string()
    }

    fn open(&self, rel: &str) -> UpdateResult<Opened> {
        if !is_valid_remote_path(rel) {
            return Err(UpdateError::Source(format!("unzulässiger Pfad „{rel}“")));
        }
        let url = format!("{}{rel}", self.base);
        let response = self.agent.get(&url).call().map_err(|e| UpdateError::Source(format!("{url}: {e}")))?;
        let status = response.status().as_u16();
        if status != 200 {
            return Err(UpdateError::Source(format!("{url}: HTTP {status}")));
        }
        let len = response.body().content_length();
        Ok(Opened { reader: Box::new(response.into_body().into_reader()), len })
    }
}

/// Prüft eine URL: `https://` immer, `http://` nur für den eigenen Rechner (lokaler Spiegel, Tests).
/// Liefert, ob der Client nur HTTPS sprechen darf (also auch Weiterleitungen nur auf HTTPS).
pub fn check_url(url: &str) -> UpdateResult<bool> {
    let url = url.trim();
    if url.starts_with("https://") {
        return Ok(true);
    }
    if let Some(rest) = url.strip_prefix("http://") {
        let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
        let host =
            if let Some(v6) = authority.strip_prefix('[') { v6.split(']').next().unwrap_or("") } else { authority.split(':').next().unwrap_or("") };
        if !authority.contains('@') && matches!(host, "127.0.0.1" | "localhost" | "::1") {
            return Ok(false);
        }
        return Err(UpdateError::Source("Unverschlüsseltes HTTP ist nur für localhost erlaubt – bitte https:// verwenden".into()));
    }
    Err(UpdateError::Source(format!("Nicht unterstützte Adresse „{url}“ (erlaubt: https://…)")))
}

/// Gemeinsamer HTTP-Client für Updates und Feeds: Zeitlimits, wenige Weiterleitungen, eigener
/// User-Agent ohne persönliche Angaben. Zusätzliche Wurzelzertifikate (z. B. Firmen-Proxy) lassen
/// sich mit der Umgebungsvariable `SENTINEL_CA_BUNDLE=<PEM-Datei>` angeben.
pub fn http_agent(https_only: bool) -> ureq::Agent {
    let mut tls = ureq::tls::TlsConfig::builder();
    if let Some(roots) = custom_roots() {
        tls = tls.root_certs(roots);
    }
    let config = ureq::Agent::config_builder()
        .tls_config(tls.build())
        .https_only(https_only)
        .http_status_as_error(false)
        .max_redirects(5)
        .user_agent(format!("Sentinel/{} (signature-update)", crate::VERSION))
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(60)))
        .timeout_per_read(Some(Duration::from_secs(60)))
        .timeout_global(Some(Duration::from_secs(30 * 60)))
        .build();
    ureq::Agent::new_with_config(config)
}

fn custom_roots() -> Option<ureq::tls::RootCerts> {
    let path = std::env::var_os("SENTINEL_CA_BUNDLE")?;
    let pem = std::fs::read(&path).ok()?;
    let certs: Vec<_> = ureq::tls::parse_pem(&pem)
        .filter_map(|item| match item {
            Ok(ureq::tls::PemItem::Certificate(cert)) => Some(cert),
            _ => None,
        })
        .collect();
    if certs.is_empty() { None } else { Some(ureq::tls::RootCerts::new_with_certs(&certs)) }
}

/// Wählt die passende Quelle: `https://…`/`http://localhost…` → HTTP, sonst ein Ordner
/// (auch `file://…`).
pub fn open_source(spec: &str) -> UpdateResult<Box<dyn Source>> {
    let spec = spec.trim();
    if spec.is_empty() {
        return Err(UpdateError::Source("keine Update-Quelle angegeben".into()));
    }
    if spec.starts_with("http://") || spec.starts_with("https://") {
        return Ok(Box::new(HttpSource::new(spec)?));
    }
    let path = spec.strip_prefix("file://").map(|p| {
        // file:///C:/Ordner → C:/Ordner
        let bytes = p.as_bytes();
        if bytes.len() >= 3 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':' { &p[1..] } else { p }
    });
    Ok(Box::new(DirSource::new(path.unwrap_or(spec))))
}

// ─── Übertragen mit Grenzen ──────────────────────────────────────────────────

const CHUNK: usize = 64 * 1024;

fn read_chunk(reader: &mut dyn Read, buf: &mut [u8], what: &str) -> UpdateResult<usize> {
    loop {
        match reader.read(buf) {
            Ok(n) => return Ok(n),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(UpdateError::Source(format!("{what}: {e}"))),
        }
    }
}

/// Liest eine kleine Datei komplett in den Speicher, höchstens `max` Bytes.
pub fn read_limited(mut opened: Opened, max: u64, what: &str, cancel: &AtomicBool) -> UpdateResult<Vec<u8>> {
    if opened.len.is_some_and(|l| l > max) {
        return Err(UpdateError::TooLarge(what.to_string()));
    }
    let mut out = Vec::new();
    let mut buf = vec![0u8; CHUNK];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(UpdateError::Cancelled);
        }
        let n = read_chunk(&mut *opened.reader, &mut buf, what)?;
        if n == 0 {
            return Ok(out);
        }
        if out.len() as u64 + n as u64 > max {
            return Err(UpdateError::TooLarge(what.to_string()));
        }
        out.extend_from_slice(&buf[..n]);
    }
}

/// Lädt nach `dest`, prüft Größe und SHA-256 **beim Schreiben** und löscht bei Fehlern die
/// Teildatei. `progress` bekommt die Anzahl der bisher geschriebenen Bytes.
pub fn download_to_file(
    mut opened: Opened,
    dest: &Path,
    expected_size: u64,
    expected_sha: &Sha256Bytes,
    what: &str,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64),
) -> UpdateResult<()> {
    let result = (|| {
        if opened.len.is_some_and(|l| l != expected_size) {
            return Err(UpdateError::HashMismatch(what.to_string()));
        }
        let mut file = std::fs::File::create(dest).map_err(|e| UpdateError::io(dest, e))?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; CHUNK];
        let mut total = 0u64;
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(UpdateError::Cancelled);
            }
            let n = read_chunk(&mut *opened.reader, &mut buf, what)?;
            if n == 0 {
                break;
            }
            total += n as u64;
            if total > expected_size {
                return Err(UpdateError::TooLarge(what.to_string()));
            }
            hasher.update(&buf[..n]);
            file.write_all(&buf[..n]).map_err(|e| UpdateError::io(dest, e))?;
            progress(total);
        }
        file.flush().map_err(|e| UpdateError::io(dest, e))?;
        if total != expected_size || hasher.finalize().as_slice() != expected_sha {
            return Err(UpdateError::HashMismatch(what.to_string()));
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(dest);
    }
    result
}

#[cfg(test)]
pub(crate) mod testserver {
    //! Winziger HTTP/1.1-Server auf Loopback für Tests (genau eine Anfrage pro Verbindung).

    use std::collections::HashMap;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    pub struct Request {
        pub path: String,
        pub headers: HashMap<String, String>,
    }

    pub struct Reply {
        pub status: u16,
        pub headers: Vec<(String, String)>,
        pub body: Vec<u8>,
    }

    impl Reply {
        pub fn ok(body: impl Into<Vec<u8>>) -> Reply {
            Reply { status: 200, headers: Vec::new(), body: body.into() }
        }
        pub fn status(status: u16) -> Reply {
            Reply { status, headers: Vec::new(), body: Vec::new() }
        }
        pub fn header(mut self, k: &str, v: &str) -> Reply {
            self.headers.push((k.to_string(), v.to_string()));
            self
        }
    }

    pub struct TestServer {
        pub base: String,
        pub hits: Arc<AtomicUsize>,
        pub log: Arc<Mutex<Vec<String>>>,
        stop: Arc<AtomicBool>,
        addr: std::net::SocketAddr,
    }

    impl TestServer {
        pub fn start(handler: impl Fn(&Request) -> Reply + Send + Sync + 'static) -> TestServer {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let stop = Arc::new(AtomicBool::new(false));
            let hits = Arc::new(AtomicUsize::new(0));
            let log = Arc::new(Mutex::new(Vec::new()));
            let (stop2, hits2, log2) = (stop.clone(), hits.clone(), log.clone());
            let handler = Arc::new(handler);
            std::thread::spawn(move || {
                for stream in listener.incoming() {
                    if stop2.load(Ordering::SeqCst) {
                        break;
                    }
                    let Ok(mut stream) = stream else { continue };
                    let (handler, hits, log) = (handler.clone(), hits2.clone(), log2.clone());
                    std::thread::spawn(move || {
                        let mut reader = BufReader::new(stream.try_clone().unwrap());
                        let mut line = String::new();
                        if reader.read_line(&mut line).is_err() {
                            return;
                        }
                        let path = line.split_whitespace().nth(1).unwrap_or("/").to_string();
                        let mut headers = HashMap::new();
                        loop {
                            let mut h = String::new();
                            if reader.read_line(&mut h).unwrap_or(0) == 0 || h.trim().is_empty() {
                                break;
                            }
                            if let Some((k, v)) = h.split_once(':') {
                                headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
                            }
                        }
                        hits.fetch_add(1, Ordering::SeqCst);
                        log.lock().unwrap().push(path.clone());
                        let reply = handler(&Request { path, headers });
                        let mut head = format!("HTTP/1.1 {} X\r\nContent-Length: {}\r\nConnection: close\r\n", reply.status, reply.body.len());
                        for (k, v) in &reply.headers {
                            head.push_str(&format!("{k}: {v}\r\n"));
                        }
                        head.push_str("\r\n");
                        let _ = stream.write_all(head.as_bytes());
                        let _ = stream.write_all(&reply.body);
                    });
                }
            });
            TestServer { base: format!("http://127.0.0.1:{}", addr.port()), hits, log, stop, addr }
        }
    }

    impl Drop for TestServer {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            let _ = std::net::TcpStream::connect(self.addr);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testserver::{Reply, TestServer};
    use super::*;
    use crate::hashing;

    fn no_cancel() -> AtomicBool {
        AtomicBool::new(false)
    }

    #[test]
    fn url_policy() {
        assert!(check_url("https://example.org/x").unwrap(), "https: nur HTTPS erlaubt");
        assert!(!check_url("http://127.0.0.1:8080/x").unwrap(), "loopback darf HTTP");
        assert!(!check_url("http://localhost/x").unwrap());
        assert!(!check_url("http://[::1]:9/x").unwrap());
        for bad in ["http://example.org/x", "http://127.0.0.1@evil.example/x", "http://localhost.evil.example/", "ftp://x", "", "irgendwas"] {
            assert!(check_url(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn dir_source_rejects_traversal() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("manifest.json"), b"{}").unwrap();
        let src = DirSource::new(dir.path());
        let data = read_limited(src.open("manifest.json").unwrap(), 100, "m", &no_cancel()).unwrap();
        assert_eq!(data, b"{}");
        for bad in ["../manifest.json", "/etc/passwd", "a/b.json", "..", ""] {
            assert!(src.open(bad).is_err(), "{bad:?}");
        }
        assert!(src.open("fehlt.json").is_err());
    }

    #[test]
    fn spec_selection() {
        assert!(open_source("").is_err());
        assert!(open_source("http://example.org").is_err());
        assert!(open_source("https://example.org/feed").is_ok());
        assert!(open_source("C:\\Feeds\\sentinel").is_ok());
        assert_eq!(open_source("file:///C:/Feeds").unwrap().describe(), "C:/Feeds");
        assert_eq!(open_source("file:///srv/feeds").unwrap().describe(), "/srv/feeds");
    }

    #[test]
    fn limits_and_hash_checks() {
        let data = vec![7u8; 10_000];
        let sha = hashing::sha256(&data);
        let mk = |d: Vec<u8>| Opened { len: Some(d.len() as u64), reader: Box::new(std::io::Cursor::new(d)) };
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("x.bin");

        assert!(matches!(read_limited(mk(data.clone()), 9_999, "x", &no_cancel()), Err(UpdateError::TooLarge(_))));
        // Quelle meldet keine Länge: Grenze greift trotzdem beim Lesen
        let unknown = Opened { len: None, reader: Box::new(std::io::Cursor::new(data.clone())) };
        assert!(matches!(read_limited(unknown, 5_000, "x", &no_cancel()), Err(UpdateError::TooLarge(_))));

        let mut seen = 0;
        download_to_file(mk(data.clone()), &dest, 10_000, &sha, "x", &no_cancel(), &mut |n| seen = n).unwrap();
        assert_eq!(seen, 10_000);
        assert_eq!(std::fs::read(&dest).unwrap(), data);

        // falsche Prüfsumme → Fehler und keine Restdatei
        let mut bad = data.clone();
        bad[5] ^= 1;
        assert!(matches!(
            download_to_file(mk(bad), &dest.with_extension("2"), 10_000, &sha, "x", &no_cancel(), &mut |_| {}),
            Err(UpdateError::HashMismatch(_))
        ));
        assert!(!dest.with_extension("2").exists());
        // zu viele Daten, obwohl die Quelle eine kleinere Länge angibt
        let lying = Opened { len: None, reader: Box::new(std::io::Cursor::new(vec![7u8; 20_000])) };
        assert!(download_to_file(lying, &dest.with_extension("3"), 10_000, &sha, "x", &no_cancel(), &mut |_| {}).is_err());
        assert!(!dest.with_extension("3").exists());
        // abgebrochen
        let cancel = AtomicBool::new(true);
        assert!(matches!(
            download_to_file(mk(data), &dest.with_extension("4"), 10_000, &sha, "x", &cancel, &mut |_| {}),
            Err(UpdateError::Cancelled)
        ));
    }

    #[test]
    fn http_source_over_loopback() {
        let server = TestServer::start(|req| match req.path.as_str() {
            "/feed/manifest.json" => Reply::ok(b"{\"hallo\":1}".to_vec()),
            "/feed/boese.json" => Reply::status(404),
            _ => Reply::status(500),
        });
        let src = HttpSource::new(&format!("{}/feed", server.base)).unwrap();
        let data = read_limited(src.open("manifest.json").unwrap(), 1000, "m", &no_cancel()).unwrap();
        assert_eq!(data, b"{\"hallo\":1}");
        let err = src.open("boese.json").err().expect("404 muss ein Fehler sein");
        assert!(err.to_string().contains("404"), "{err}");
        assert!(src.open("../x").is_err());
        assert!(server.hits.load(Ordering::SeqCst) >= 2);
    }

    #[test]
    fn http_source_refuses_plain_http_to_foreign_hosts() {
        assert!(HttpSource::new("http://example.org/feed").is_err());
    }
}
