//! Speicherort der Updates im Datenordner:
//!
//! ```text
//! feed/
//!   current/    aktives Paket: manifest.json, manifest.sig und alle Dateien
//!   previous/   das Paket davor (für „Zurücksetzen“)
//!   staging/    Download in Arbeit (wird bei Fehlern/Abbruch verworfen)
//!   external/   Hash-Listen externer Feeds (siehe feeds.rs)
//!   state.json  Zeitpunkte, letzter Fehler, gesperrte Versionen
//!   update.lock verhindert parallele Updates (GUI und CLI gleichzeitig)
//! ```
//!
//! Ein neues Paket wird vollständig in `staging/` aufgebaut und geprüft und erst dann durch
//! Umbenennen der Ordner aktiviert. Bei einem Absturz mittendrin bleibt immer ein vollständiges
//! Paket erhalten ([`FeedStore::recover`]).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use serde::{Deserialize, Serialize};

use super::crypto::{self, TrustStore, TrustedKey};
use super::error::{UpdateError, UpdateResult};
use super::manifest::{MANIFEST_FILE, Manifest, ManifestFile, SIGNATURE_FILE};
use crate::hashing;
use crate::paths::{DataPaths, write_atomic};

const LOCK_STALE_AFTER: Duration = Duration::from_secs(20 * 60);

/// Was wir über frühere Update-Versuche wissen (`feed/state.json`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateState {
    /// Letzter Versuch (Unix-Sekunden), egal ob erfolgreich.
    pub last_attempt: Option<i64>,
    /// Letzte erfolgreiche Verbindung zur Quelle (neu installiert oder bestätigt aktuell).
    pub last_success: Option<i64>,
    pub installed_at: Option<i64>,
    /// Fehlermeldung des letzten Versuchs, `None` nach Erfolg.
    pub last_error: Option<String>,
    /// Zurückgesetzte Versionen; sie werden nicht erneut installiert.
    pub blocked_versions: Vec<u64>,
    /// Quelle des letzten Versuchs (Anzeige).
    pub source: String,
    /// Letzte Aktualisierung der externen Feeds.
    pub last_feed_refresh: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct FeedStore {
    dir: PathBuf,
}

impl FeedStore {
    pub fn new(paths: &DataPaths) -> Self {
        FeedStore { dir: paths.feed_dir() }
    }

    pub fn at(dir: impl Into<PathBuf>) -> Self {
        FeedStore { dir: dir.into() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn current_dir(&self) -> PathBuf {
        self.dir.join("current")
    }

    pub fn previous_dir(&self) -> PathBuf {
        self.dir.join("previous")
    }

    pub fn staging_dir(&self) -> PathBuf {
        self.dir.join("staging")
    }

    pub fn external_dir(&self) -> PathBuf {
        self.dir.join("external")
    }

    fn previous_tmp_dir(&self) -> PathBuf {
        self.dir.join("previous.tmp")
    }

    fn state_file(&self) -> PathBuf {
        self.dir.join("state.json")
    }

    pub fn load_state(&self) -> UpdateState {
        std::fs::read(self.state_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save_state(&self, state: &UpdateState) -> UpdateResult<()> {
        let path = self.state_file();
        write_atomic(&path, &serde_json::to_vec_pretty(state)?).map_err(|e| UpdateError::io(&path, e))
    }

    /// Ändert den Zustand unter Sperre; Fehler beim Speichern sind nicht kritisch.
    pub fn update_state(&self, f: impl FnOnce(&mut UpdateState)) {
        let mut state = self.load_state();
        f(&mut state);
        if let Err(e) = self.save_state(&state) {
            log::warn!("Update-Zustand konnte nicht gespeichert werden: {e}");
        }
    }

    /// Sperrt den Speicher gegen parallele Updates. Eine Sperre, die älter als 20 Minuten ist
    /// (abgestürzter Prozess), wird übernommen.
    pub fn lock(&self) -> UpdateResult<StoreLock> {
        std::fs::create_dir_all(&self.dir).map_err(|e| UpdateError::io(&self.dir, e))?;
        let path = self.dir.join("update.lock");
        for _ in 0..2 {
            match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut f) => {
                    use std::io::Write;
                    let _ = writeln!(f, "pid {}", std::process::id());
                    return Ok(StoreLock { path, last_touch: std::cell::Cell::new(None) });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let age = std::fs::metadata(&path)
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| SystemTime::now().duration_since(t).ok())
                        .unwrap_or_default();
                    if age > LOCK_STALE_AFTER {
                        let _ = std::fs::remove_file(&path);
                        continue;
                    }
                    return Err(UpdateError::Busy);
                }
                Err(e) => return Err(UpdateError::io(&path, e)),
            }
        }
        Err(UpdateError::Busy)
    }

    /// Räumt nach einem Absturz auf. Nur mit gehaltener Sperre aufrufen.
    pub fn recover(&self) {
        let (cur, prev, tmp) = (self.current_dir(), self.previous_dir(), self.previous_tmp_dir());
        if !cur.exists() && tmp.exists() {
            // Absturz zwischen „current wegsichern“ und „staging aktivieren“
            let _ = rename_retry(&tmp, &cur);
        }
        if tmp.exists() {
            if prev.exists() {
                let _ = std::fs::remove_dir_all(&tmp);
            } else {
                let _ = rename_retry(&tmp, &prev);
            }
        }
        let _ = std::fs::remove_dir_all(self.staging_dir());
    }

    /// Legt einen leeren Arbeitsordner an.
    pub fn prepare_staging(&self) -> UpdateResult<PathBuf> {
        let staging = self.staging_dir();
        let _ = std::fs::remove_dir_all(&staging);
        std::fs::create_dir_all(&staging).map_err(|e| UpdateError::io(&staging, e))?;
        Ok(staging)
    }

    pub fn discard_staging(&self) {
        let _ = std::fs::remove_dir_all(self.staging_dir());
    }

    /// Macht `staging/` zum aktiven Paket; das bisherige wird zu `previous/`.
    pub fn commit(&self) -> UpdateResult<()> {
        let (cur, prev, stg, tmp) = (self.current_dir(), self.previous_dir(), self.staging_dir(), self.previous_tmp_dir());
        let _ = std::fs::remove_dir_all(&tmp);
        let had_current = cur.exists();
        if had_current {
            rename_retry(&cur, &tmp).map_err(|e| UpdateError::io(&cur, e))?;
        }
        if let Err(e) = rename_retry(&stg, &cur) {
            if had_current {
                let _ = rename_retry(&tmp, &cur); // altes Paket wiederherstellen
            }
            return Err(UpdateError::io(&stg, e));
        }
        if had_current {
            let _ = std::fs::remove_dir_all(&prev);
            if rename_retry(&tmp, &prev).is_err() {
                let _ = std::fs::remove_dir_all(&tmp);
            }
        }
        Ok(())
    }

    /// Stellt das vorherige Paket wieder her und merkt sich die zurückgesetzte Version, damit sie
    /// nicht sofort wieder installiert wird. Gibt die zurückgesetzte Version zurück.
    pub fn rollback(&self) -> UpdateResult<u64> {
        let (cur, prev) = (self.current_dir(), self.previous_dir());
        if !prev.join(MANIFEST_FILE).exists() {
            return Err(UpdateError::NothingToRollBack);
        }
        let bad_version = read_version_unverified(&cur);
        let trash = self.dir.join("rollback.tmp");
        let _ = std::fs::remove_dir_all(&trash);
        if cur.exists() {
            rename_retry(&cur, &trash).map_err(|e| UpdateError::io(&cur, e))?;
        }
        if let Err(e) = rename_retry(&prev, &cur) {
            let _ = rename_retry(&trash, &cur);
            return Err(UpdateError::io(&prev, e));
        }
        let _ = std::fs::remove_dir_all(&trash);
        if bad_version != 0 {
            self.update_state(|s| {
                if !s.blocked_versions.contains(&bad_version) {
                    s.blocked_versions.push(bad_version);
                }
            });
        }
        Ok(bad_version)
    }

    /// Entfernt alle installierten Pakete (nicht die externen Feeds); danach gelten wieder nur die
    /// eingebauten Regeln, bis ein neues Update kommt.
    pub fn reset(&self) {
        for d in [self.current_dir(), self.previous_dir(), self.previous_tmp_dir(), self.staging_dir()] {
            let _ = std::fs::remove_dir_all(d);
        }
        self.update_state(|s| s.blocked_versions.clear());
    }

    /// Das aktive Paket (Signatur geprüft), sonst das vorherige – falls das aktive beschädigt ist.
    /// Der Rückgabewert sagt, ob auf das vorherige ausgewichen wurde. Probleme landen in `warnings`.
    pub fn open_active(&self, trust: &TrustStore, warnings: &mut Vec<String>) -> Option<(VerifiedSet, bool)> {
        // Während eines Austauschs kann kurz nur `previous.tmp` existieren.
        let candidates = [(self.current_dir(), false), (self.previous_tmp_dir(), true), (self.previous_dir(), true)];
        for (dir, is_fallback) in candidates {
            match VerifiedSet::open(&dir, trust) {
                Ok(Some(set)) => return Some((set, is_fallback)),
                Ok(None) => {}
                Err(e) => warnings.push(format!(
                    "Signatur-Update in „{}“ unbrauchbar: {e}",
                    dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
                )),
            }
        }
        None
    }
}

pub struct StoreLock {
    path: PathBuf,
    last_touch: std::cell::Cell<Option<Instant>>,
}

impl StoreLock {
    /// Hält die Sperre bei langen Downloads „frisch“ (höchstens alle 30 Sekunden), damit sie nicht als
    /// verwaist gilt und von einem anderen Programm übernommen wird.
    pub fn touch(&self) {
        if self.last_touch.get().is_some_and(|t| t.elapsed() < Duration::from_secs(30)) {
            return;
        }
        self.last_touch.set(Some(Instant::now()));
        if let Ok(file) = std::fs::OpenOptions::new().write(true).open(&self.path) {
            let _ = file.set_modified(SystemTime::now());
        }
    }
}

impl Drop for StoreLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn rename_retry(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut last = None;
    for attempt in 0..4 {
        match std::fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last = Some(e);
                // Unter Windows halten Indexer/Virenscanner Ordner kurz geöffnet.
                std::thread::sleep(Duration::from_millis(80 * (attempt + 1)));
            }
        }
    }
    Err(last.unwrap_or_else(|| std::io::Error::other("rename")))
}

fn read_version_unverified(dir: &Path) -> u64 {
    #[derive(Deserialize)]
    struct V {
        version: u64,
    }
    std::fs::read(dir.join(MANIFEST_FILE)).ok().and_then(|b| serde_json::from_slice::<V>(&b).ok()).map(|v| v.version).unwrap_or(0)
}

/// Ein Paket auf der Platte, dessen Manifest-Signatur geprüft ist.
#[derive(Debug, Clone)]
pub struct VerifiedSet {
    pub dir: PathBuf,
    pub manifest: Manifest,
    pub key: TrustedKey,
}

impl VerifiedSet {
    /// `Ok(None)`, wenn dort kein Paket liegt; `Err`, wenn es beschädigt oder nicht vertrauenswürdig ist.
    pub fn open(dir: &Path, trust: &TrustStore) -> UpdateResult<Option<VerifiedSet>> {
        let manifest_path = dir.join(MANIFEST_FILE);
        let bytes = match std::fs::read(&manifest_path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(UpdateError::io(&manifest_path, e)),
        };
        let sig_path = dir.join(SIGNATURE_FILE);
        let sig = std::fs::read(&sig_path).map_err(|e| UpdateError::io(&sig_path, e))?;
        let key = crypto::verify_manifest(trust, &bytes, &sig)?.clone();
        let manifest = Manifest::parse(&bytes)?;
        Ok(Some(VerifiedSet { dir: dir.to_path_buf(), manifest, key }))
    }

    pub fn path_of(&self, file: &ManifestFile) -> PathBuf {
        self.dir.join(&file.name)
    }

    /// Liest eine Datei und prüft Größe und Prüfsumme gegen das signierte Manifest.
    pub fn read_file(&self, file: &ManifestFile) -> UpdateResult<Vec<u8>> {
        let path = self.path_of(file);
        let meta = std::fs::metadata(&path).map_err(|e| UpdateError::io(&path, e))?;
        if meta.len() != file.raw_size {
            return Err(UpdateError::HashMismatch(file.name.clone()));
        }
        let bytes = std::fs::read(&path).map_err(|e| UpdateError::io(&path, e))?;
        if hashing::to_hex(&hashing::sha256(&bytes)) != file.raw_sha256.to_ascii_lowercase() {
            return Err(UpdateError::HashMismatch(file.name.clone()));
        }
        Ok(bytes)
    }

    /// Ist die Datei vorhanden und unverändert? (ohne sie komplett zu behalten)
    pub fn file_is_intact(&self, file: &ManifestFile) -> bool {
        self.read_file(file).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::crypto::{generate_signing_key, sign_manifest};
    use crate::update::manifest::{Compression, PackKind};

    /// Schreibt ein minimal gültiges, signiertes Paket in `dir`.
    pub(crate) fn write_set(dir: &Path, key: &ed25519_dalek::SigningKey, version: u64, content: &str) {
        std::fs::create_dir_all(dir).unwrap();
        let sha = hashing::to_hex(&hashing::sha256(content.as_bytes()));
        let manifest = Manifest {
            format: 1,
            name: "Test".into(),
            channel: "stable".into(),
            version,
            created: 1_000,
            valid_until: None,
            min_engine: String::new(),
            notes: String::new(),
            files: vec![ManifestFile {
                name: "h.hashes".into(),
                kind: PackKind::Hashes,
                sha256: sha.clone(),
                size: content.len() as u64,
                compression: Compression::None,
                raw_sha256: sha,
                raw_size: content.len() as u64,
            }],
        };
        let bytes = serde_json::to_vec_pretty(&manifest).unwrap();
        std::fs::write(dir.join(MANIFEST_FILE), &bytes).unwrap();
        std::fs::write(dir.join(SIGNATURE_FILE), serde_json::to_vec(&sign_manifest(key, &bytes)).unwrap()).unwrap();
        std::fs::write(dir.join("h.hashes"), content).unwrap();
    }

    fn trust_for(key: &ed25519_dalek::SigningKey) -> TrustStore {
        TrustStore::from_keys(vec![TrustedKey::new("t", key.verifying_key(), false)])
    }

    #[test]
    fn commit_rotates_and_rollback_blocks_the_bad_version() {
        let dir = tempfile::tempdir().unwrap();
        let store = FeedStore::at(dir.path().join("feed"));
        let key = generate_signing_key().unwrap();
        let trust = trust_for(&key);

        write_set(&store.prepare_staging().unwrap(), &key, 1, "eins");
        store.commit().unwrap();
        assert!(!store.staging_dir().exists());
        assert!(!store.previous_dir().exists(), "beim ersten Mal gibt es kein Vorgänger-Paket");

        write_set(&store.prepare_staging().unwrap(), &key, 2, "zwei");
        store.commit().unwrap();
        let mut w = Vec::new();
        assert_eq!(store.open_active(&trust, &mut w).unwrap().0.manifest.version, 2);
        assert_eq!(VerifiedSet::open(&store.previous_dir(), &trust).unwrap().unwrap().manifest.version, 1);

        assert_eq!(store.rollback().unwrap(), 2);
        assert_eq!(store.open_active(&trust, &mut w).unwrap().0.manifest.version, 1);
        assert!(store.load_state().blocked_versions.contains(&2));
        assert!(matches!(store.rollback(), Err(UpdateError::NothingToRollBack)));
    }

    #[test]
    fn crash_recovery_keeps_a_complete_set() {
        let dir = tempfile::tempdir().unwrap();
        let store = FeedStore::at(dir.path().join("feed"));
        let key = generate_signing_key().unwrap();
        let trust = trust_for(&key);
        write_set(&store.prepare_staging().unwrap(), &key, 1, "eins");
        store.commit().unwrap();

        // Absturz nach „current wegsichern“, vor „staging aktivieren“
        std::fs::rename(store.current_dir(), store.dir().join("previous.tmp")).unwrap();
        std::fs::create_dir_all(store.staging_dir()).unwrap();
        std::fs::write(store.staging_dir().join("halb.bin"), b"x").unwrap();
        let mut w = Vec::new();
        // schon der Lesezugriff findet das Paket
        assert_eq!(store.open_active(&trust, &mut w).unwrap().0.manifest.version, 1);
        store.recover();
        assert!(store.current_dir().join(MANIFEST_FILE).exists());
        assert!(!store.staging_dir().exists());
        assert!(!store.dir().join("previous.tmp").exists());
    }

    #[test]
    fn tampered_files_and_untrusted_keys_are_detected() {
        let dir = tempfile::tempdir().unwrap();
        let key = generate_signing_key().unwrap();
        let set_dir = dir.path().join("set");
        write_set(&set_dir, &key, 5, "inhalt");
        let trust = trust_for(&key);
        let set = VerifiedSet::open(&set_dir, &trust).unwrap().unwrap();
        let f = set.manifest.files[0].clone();
        assert_eq!(set.read_file(&f).unwrap(), b"inhalt");

        std::fs::write(set_dir.join("h.hashes"), "inhalx").unwrap(); // gleiche Länge, anderer Inhalt
        assert!(matches!(set.read_file(&f), Err(UpdateError::HashMismatch(_))));
        std::fs::write(set_dir.join("h.hashes"), "kuerzer").unwrap();
        assert!(!set.file_is_intact(&f));

        // Manifest verändert → Signatur passt nicht mehr
        let mut m = std::fs::read(set_dir.join(MANIFEST_FILE)).unwrap();
        m.extend_from_slice(b" ");
        std::fs::write(set_dir.join(MANIFEST_FILE), m).unwrap();
        assert!(VerifiedSet::open(&set_dir, &trust).is_err());

        // fremder Schlüssel
        let other = trust_for(&generate_signing_key().unwrap());
        write_set(&dir.path().join("set2"), &key, 6, "x");
        assert!(matches!(VerifiedSet::open(&dir.path().join("set2"), &other), Err(UpdateError::UnknownKey(_))));
        assert!(VerifiedSet::open(&dir.path().join("fehlt"), &trust).unwrap().is_none());
    }

    #[test]
    fn broken_active_set_falls_back_to_previous() {
        let dir = tempfile::tempdir().unwrap();
        let store = FeedStore::at(dir.path().join("feed"));
        let key = generate_signing_key().unwrap();
        let trust = trust_for(&key);
        for (v, c) in [(1, "eins"), (2, "zwei")] {
            write_set(&store.prepare_staging().unwrap(), &key, v, c);
            store.commit().unwrap();
        }
        std::fs::write(store.current_dir().join(SIGNATURE_FILE), b"muell").unwrap();
        let mut warnings = Vec::new();
        let (set, fallback) = store.open_active(&trust, &mut warnings).unwrap();
        assert!(fallback);
        assert_eq!(set.manifest.version, 1);
        assert_eq!(warnings.len(), 1, "{warnings:?}");
    }

    #[test]
    fn lock_is_exclusive_and_stale_locks_are_taken_over() {
        let dir = tempfile::tempdir().unwrap();
        let store = FeedStore::at(dir.path().join("feed"));
        let lock = store.lock().unwrap();
        assert!(matches!(store.lock(), Err(UpdateError::Busy)));
        drop(lock);
        let lock2 = store.lock().unwrap();
        // Sperre als „uralt“ markieren
        let path = store.dir().join("update.lock");
        let f = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
        f.set_modified(SystemTime::now() - Duration::from_secs(3600)).unwrap();
        drop(f);
        let taken = store.lock().unwrap();
        drop(taken);
        drop(lock2);
        assert!(!path.exists());
    }

    #[test]
    fn long_downloads_keep_their_lock_fresh() {
        let dir = tempfile::tempdir().unwrap();
        let store = FeedStore::at(dir.path().join("feed"));
        let lock = store.lock().unwrap();
        let path = store.dir().join("update.lock");
        let age = |secs| {
            let f = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
            f.set_modified(SystemTime::now() - Duration::from_secs(secs)).unwrap();
        };
        // Ohne Herzschlag gilt eine Sperre nach 20 Minuten als verwaist …
        age(3600);
        // … mit Herzschlag nicht (der erste Aufruf frischt sofort auf).
        lock.touch();
        assert!(matches!(store.lock(), Err(UpdateError::Busy)), "frisch gehaltene Sperre darf nicht übernommen werden");
        // Zu häufiges Auffrischen wird übersprungen (keine Dateizugriffe im Takt der Downloads).
        age(3600);
        lock.touch();
        assert!(store.lock().is_ok(), "innerhalb von 30 Sekunden wird nicht erneut aufgefrischt");
    }

    #[test]
    fn state_roundtrip_and_reset() {
        let dir = tempfile::tempdir().unwrap();
        let store = FeedStore::at(dir.path().join("feed"));
        assert!(store.load_state().last_success.is_none());
        store.update_state(|s| {
            s.last_success = Some(42);
            s.blocked_versions.push(7);
        });
        assert_eq!(store.load_state().last_success, Some(42));
        store.reset();
        assert!(store.load_state().blocked_versions.is_empty());
        assert_eq!(store.load_state().last_success, Some(42));
    }
}
