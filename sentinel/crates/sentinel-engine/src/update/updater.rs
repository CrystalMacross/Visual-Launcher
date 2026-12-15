//! Prüfen, Herunterladen und Installieren eines Update-Pakets.
//!
//! Ablauf (jede Stufe kann abbrechen, installiert wird erst ganz am Ende):
//!
//! 1. `manifest.json` und `manifest.sig` holen, **Signatur prüfen**, erst dann das Manifest lesen
//! 2. Format, Mindestversion, Ablauf und Versionsnummer prüfen (keine Rückstufung)
//! 3. Nur geänderte Dateien laden (Vergleich über SHA-256); jede Datei wird beim Schreiben gegen die
//!    signierte Prüfsumme geprüft, erst danach entpackt
//! 4. Das vollständige Paket in `staging/` mit den eingebauten Regeln zur Probe laden
//!    (gültiges JSON, EICAR-Selbsttest, keine auffällige Schrumpfung)
//! 5. Ordner austauschen – das bisherige Paket bleibt als `previous/` für „Zurücksetzen“

use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use sha2::{Digest, Sha256};

use super::crypto::{self, TrustStore};
use super::error::{UpdateError, UpdateResult};
use super::manifest::{Compression, MANIFEST_FILE, MAX_MANIFEST_BYTES, Manifest, ManifestFile, PackKind, SIGNATURE_FILE};
use super::source::{Source, download_to_file, read_limited};
use super::store::{FeedStore, StoreLock, UpdateState, VerifiedSet};
use crate::filetype::FileKind;
use crate::hashing::{self, Sha256Bytes};
use crate::journal::now_ts;
use crate::paths::DataPaths;
use crate::signatures::SignatureDbBuilder;

const SIGNATURE_MAX: u64 = 4096;
/// Ein Update darf nicht mehr als die Hälfte der bisherigen Hash-Daten verlieren (Schutz vor
/// einem versehentlich leeren Paket des Veröffentlichers).
const SHRINK_GUARD_MIN_BYTES: u64 = 1 << 20;

#[derive(Debug, Clone, Copy, Default)]
pub struct UpdateOptions {
    /// Nur nachsehen, ob es etwas Neues gibt.
    pub check_only: bool,
    /// Dieselbe Version erneut installieren (Reparatur), zurückgesetzte Versionen zulassen und den
    /// Schrumpf-Schutz abschalten. Eine ältere Version wird nie installiert.
    pub force: bool,
}

#[derive(Debug, Clone)]
pub enum UpdateEvent {
    Connecting,
    Verifying,
    Downloading {
        file: String,
        done: u64,
        total: u64,
    },
    Installing,
    /// Ein externer Feed wird aktualisiert (nur bei [`super::refresh_all`]).
    Feed {
        name: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateOutcome {
    UpToDate {
        version: u64,
    },
    /// Die Quelle bietet nur eine vom Anwender zurückgesetzte Version an.
    Skipped {
        version: u64,
    },
    /// Nur-Prüfen: es gibt etwas Neues.
    Available {
        version: u64,
        files: usize,
        bytes: u64,
    },
    Installed {
        from: Option<u64>,
        to: u64,
        files_downloaded: usize,
        bytes_downloaded: u64,
        rules: usize,
        hashes: usize,
    },
}

/// Prüft die Quelle und installiert bei Bedarf ein neues Paket.
pub fn run_update(
    paths: &DataPaths,
    trust: &TrustStore,
    source: &dyn Source,
    opts: UpdateOptions,
    cancel: &AtomicBool,
    on_event: &mut dyn FnMut(UpdateEvent),
) -> UpdateResult<UpdateOutcome> {
    if trust.is_empty() {
        return Err(UpdateError::NoTrustedKeys);
    }
    let store = FeedStore::new(paths);
    let lock = store.lock()?;
    store.recover();
    let now = now_ts();
    store.update_state(|s| {
        s.last_attempt = Some(now);
        s.source = source.describe();
    });

    let result = update_locked(&store, &lock, trust, source, opts, cancel, on_event, now);
    store.discard_staging();
    store.update_state(|s| match &result {
        Ok(outcome) => {
            s.last_error = None;
            s.last_success = Some(now);
            if matches!(outcome, UpdateOutcome::Installed { .. }) {
                s.installed_at = Some(now);
            }
        }
        Err(UpdateError::Cancelled) => {}
        Err(e) => s.last_error = Some(e.to_string()),
    });
    result
}

fn hash_bytes(m: &Manifest) -> u64 {
    m.files.iter().filter(|f| f.kind == PackKind::Hashes).map(|f| f.raw_size).sum()
}

#[allow(clippy::too_many_arguments)]
fn update_locked(
    store: &FeedStore,
    lock: &StoreLock,
    trust: &TrustStore,
    source: &dyn Source,
    opts: UpdateOptions,
    cancel: &AtomicBool,
    on_event: &mut dyn FnMut(UpdateEvent),
    now: i64,
) -> UpdateResult<UpdateOutcome> {
    on_event(UpdateEvent::Connecting);
    let manifest_bytes = read_limited(source.open(MANIFEST_FILE)?, MAX_MANIFEST_BYTES as u64, MANIFEST_FILE, cancel)?;
    let sig_bytes = read_limited(source.open(SIGNATURE_FILE)?, SIGNATURE_MAX, SIGNATURE_FILE, cancel)?;

    on_event(UpdateEvent::Verifying);
    // Erst die Signatur, dann das Manifest auswerten.
    crypto::verify_manifest(trust, &manifest_bytes, &sig_bytes)?;
    let manifest = Manifest::parse(&manifest_bytes)?;
    manifest.check_engine()?;
    manifest.check_freshness(now)?;

    let state = store.load_state();
    let mut ignored = Vec::new();
    let installed = store.open_active(trust, &mut ignored).map(|(set, _)| set);
    let installed_version = installed.as_ref().map(|s| s.manifest.version);
    if let Some(v) = installed_version
        && manifest.version < v
    {
        return Err(UpdateError::Rollback { offered: manifest.version, installed: v });
    }
    if !opts.force {
        if state.blocked_versions.contains(&manifest.version) {
            return Ok(UpdateOutcome::Skipped { version: manifest.version });
        }
        if installed_version == Some(manifest.version) {
            return Ok(UpdateOutcome::UpToDate { version: manifest.version });
        }
        if let Some(inst) = &installed {
            let (old, new) = (hash_bytes(&inst.manifest), hash_bytes(&manifest));
            if old > SHRINK_GUARD_MIN_BYTES && new * 2 < old {
                return Err(UpdateError::Validation(
                    "Das Paket enthält weniger als die Hälfte der bisherigen Hash-Signaturen – das sieht nach einem Fehler beim Veröffentlichen aus. Mit „erzwingen“ trotzdem installieren.".into(),
                ));
            }
        }
    }

    // Nur Dateien laden, die sich geändert haben.
    let plan: Vec<(&ManifestFile, bool)> = manifest
        .files
        .iter()
        .map(|f| {
            let reusable = installed
                .as_ref()
                .and_then(|i| i.manifest.file(&f.name))
                .is_some_and(|old| old.raw_sha256.eq_ignore_ascii_case(&f.raw_sha256) && old.raw_size == f.raw_size);
            (f, reusable)
        })
        .collect();
    let download_total: u64 = plan.iter().filter(|(_, reuse)| !reuse).map(|(f, _)| f.size).sum();
    if opts.check_only {
        return Ok(UpdateOutcome::Available { version: manifest.version, files: plan.iter().filter(|(_, r)| !r).count(), bytes: download_total });
    }

    let staging = store.prepare_staging()?;
    let (mut files_downloaded, mut bytes_done) = (0usize, 0u64);
    on_event(UpdateEvent::Downloading { file: String::new(), done: 0, total: download_total });
    for (file, reuse) in plan {
        if cancel.load(Ordering::Relaxed) {
            return Err(UpdateError::Cancelled);
        }
        let dest = staging.join(&file.name);
        let reused = reuse
            && installed
                .as_ref()
                .and_then(|i| i.manifest.file(&file.name).and_then(|old| i.read_file(old).ok()))
                .is_some_and(|bytes| std::fs::write(&dest, bytes).is_ok());
        if reused {
            continue;
        }
        let opened = source.open(&file.remote_path())?;
        let base = bytes_done;
        fetch_file(opened, file, &dest, cancel, &mut |n| {
            lock.touch();
            on_event(UpdateEvent::Downloading { file: file.name.clone(), done: base + n, total: download_total })
        })?;
        bytes_done += file.size;
        files_downloaded += 1;
    }
    std::fs::write(staging.join(MANIFEST_FILE), &manifest_bytes).map_err(|e| UpdateError::io(staging.join(MANIFEST_FILE), e))?;
    std::fs::write(staging.join(SIGNATURE_FILE), &sig_bytes).map_err(|e| UpdateError::io(staging.join(SIGNATURE_FILE), e))?;

    on_event(UpdateEvent::Installing);
    let (rules, hashes) = validate_staged(&staging, trust)?;
    if cancel.load(Ordering::Relaxed) {
        return Err(UpdateError::Cancelled);
    }
    store.commit()?;
    Ok(UpdateOutcome::Installed { from: installed_version, to: manifest.version, files_downloaded, bytes_downloaded: bytes_done, rules, hashes })
}

/// Lädt das fertig aufgebaute Paket zur Probe (aus dem Staging-Ordner, genau so wie es später
/// gelesen wird). Gibt `(Regeln, Hashes)` des Pakets zurück.
fn validate_staged(staging: &Path, trust: &TrustStore) -> UpdateResult<(usize, usize)> {
    let set = VerifiedSet::open(staging, trust)?.ok_or_else(|| UpdateError::Validation("Das Manifest fehlt im Arbeitsordner".into()))?;
    let mut builder = SignatureDbBuilder::new();
    builder.add_builtin();
    let load = builder.add_feed_set(&set, false);
    if !load.errors.is_empty() {
        return Err(UpdateError::Validation(load.errors.join("; ")));
    }
    let db = builder.build();

    // Selbsttest: ein Paket darf die Testdatei weder freigeben noch die eingebauten Regeln aushebeln.
    let eicar = crate::testfiles::eicar();
    let digest = hashing::sha256(eicar.as_bytes());
    if db.is_allowed(&digest) {
        return Err(UpdateError::Validation("Das Paket gibt die EICAR-Testdatei frei und würde den Selbsttest aushebeln".into()));
    }
    let detected = db.lookup_hash(&digest).is_some()
        || db.scan(eicar.as_bytes(), FileKind::Text, eicar.len() as u64).iter().any(|h| &*h.name == "EICAR-Test-File");
    if !detected {
        return Err(UpdateError::Validation("Mit diesem Paket erkennt Sentinel die EICAR-Testdatei nicht mehr".into()));
    }
    Ok((load.summary.rules, load.summary.hashes))
}

fn digest_of(hex: &str) -> UpdateResult<Sha256Bytes> {
    hashing::parse_sha256(hex).ok_or_else(|| UpdateError::BadManifest(format!("ungültige Prüfsumme „{hex}“")))
}

/// Lädt eine Datei des Pakets nach `dest`: erst die gespeicherten Bytes gegen die signierte Prüfsumme
/// prüfen, **dann** (bei gzip) entpacken und die entpackten Bytes noch einmal prüfen. Unbeglaubigte
/// Daten erreichen so nie den Entpacker.
fn fetch_file(
    opened: super::source::Opened,
    file: &ManifestFile,
    dest: &Path,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64),
) -> UpdateResult<()> {
    match file.compression {
        Compression::None => download_to_file(opened, dest, file.size, &digest_of(&file.sha256)?, &file.name, cancel, progress),
        Compression::Gzip => {
            let part = dest.with_file_name(format!("{}.gz.part", file.name));
            let result = download_to_file(opened, &part, file.size, &digest_of(&file.sha256)?, &file.name, cancel, progress).and_then(|()| {
                let input = std::fs::File::open(&part).map_err(|e| UpdateError::io(&part, e))?;
                let output = std::fs::File::create(dest).map_err(|e| UpdateError::io(dest, e))?;
                let mut output = std::io::BufWriter::new(output);
                gunzip_into(input, &mut output, file.raw_size, &digest_of(&file.raw_sha256)?, &file.name, cancel)?;
                output.flush().map_err(|e| UpdateError::io(dest, e))
            });
            let _ = std::fs::remove_file(&part);
            if result.is_err() {
                let _ = std::fs::remove_file(dest);
            }
            result
        }
    }
}

/// Entpackt gzip mit harter Obergrenze (`raw_size`) und prüft Länge und SHA-256 des Ergebnisses.
pub(crate) fn gunzip_into(
    input: impl Read,
    output: &mut impl Write,
    raw_size: u64,
    raw_sha: &Sha256Bytes,
    what: &str,
    cancel: &AtomicBool,
) -> UpdateResult<()> {
    let mut decoder = flate2::read::GzDecoder::new(input);
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(UpdateError::Cancelled);
        }
        let n = decoder.read(&mut buf).map_err(|e| UpdateError::Other(format!("„{what}“ lässt sich nicht entpacken: {e}")))?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > raw_size {
            return Err(UpdateError::TooLarge(what.to_string()));
        }
        hasher.update(&buf[..n]);
        output.write_all(&buf[..n]).map_err(|e| UpdateError::Other(format!("Schreibfehler bei „{what}“: {e}")))?;
    }
    if total != raw_size || hasher.finalize().as_slice() != raw_sha {
        return Err(UpdateError::HashMismatch(what.to_string()));
    }
    Ok(())
}

/// Ein im Speicher liegendes gespeichertes Stück (wie in der Quelle) prüfen und entpacken.
/// Für den Veröffentlicher (`pack verify`).
pub(crate) fn unpack_bytes(stored: &[u8], file: &ManifestFile) -> UpdateResult<Vec<u8>> {
    if stored.len() as u64 != file.size || hashing::sha256(stored) != digest_of(&file.sha256)? {
        return Err(UpdateError::HashMismatch(file.name.clone()));
    }
    match file.compression {
        Compression::None => Ok(stored.to_vec()),
        Compression::Gzip => {
            let mut out = Vec::with_capacity(file.raw_size as usize);
            gunzip_into(stored, &mut out, file.raw_size, &digest_of(&file.raw_sha256)?, &file.name, &AtomicBool::new(false))?;
            Ok(out)
        }
    }
}

// ─── Status ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct InstalledInfo {
    pub name: String,
    pub channel: String,
    pub version: u64,
    pub created: i64,
    pub valid_until: Option<i64>,
    pub key_label: String,
    pub key_id: String,
    pub files: usize,
    pub notes: String,
    /// Es wird das vorherige Paket verwendet, weil das aktive beschädigt ist.
    pub fallback: bool,
}

#[derive(Debug, Clone)]
pub struct KeyInfo {
    pub id: String,
    pub label: String,
    pub builtin: bool,
}

/// Zusammenfassung für Anzeige (GUI/CLI), ohne Netzwerk und ohne die Dateien zu laden.
#[derive(Debug, Clone)]
pub struct UpdateStatus {
    pub keys: Vec<KeyInfo>,
    pub installed: Option<InstalledInfo>,
    pub has_previous: bool,
    pub state: UpdateState,
    pub warnings: Vec<String>,
}

impl UpdateStatus {
    /// Updates sind nur mit mindestens einem vertrauenswürdigen Schlüssel möglich.
    pub fn enabled(&self) -> bool {
        !self.keys.is_empty()
    }
}

pub fn status(paths: &DataPaths) -> UpdateStatus {
    let trust = TrustStore::load(paths);
    let store = FeedStore::new(paths);
    let mut warnings = trust.warnings.clone();
    let installed = store.open_active(&trust, &mut warnings).map(|(set, fallback)| InstalledInfo {
        name: set.manifest.name.clone(),
        channel: set.manifest.channel.clone(),
        version: set.manifest.version,
        created: set.manifest.created,
        valid_until: set.manifest.valid_until,
        key_label: set.key.label.clone(),
        key_id: set.key.id.clone(),
        files: set.manifest.files.len(),
        notes: set.manifest.notes.clone(),
        fallback,
    });
    UpdateStatus {
        keys: trust.keys().iter().map(|k| KeyInfo { id: k.id.clone(), label: k.label.clone(), builtin: k.builtin }).collect(),
        installed,
        has_previous: store.previous_dir().join(MANIFEST_FILE).exists(),
        state: store.load_state(),
        warnings,
    }
}

/// Setzt das vorherige Paket wieder ein (Versionssperre inklusive). Gibt die zurückgesetzte Version zurück.
pub fn rollback(paths: &DataPaths) -> UpdateResult<u64> {
    let store = FeedStore::new(paths);
    let _lock = store.lock()?;
    store.recover();
    store.rollback()
}

/// Entfernt alle installierten Update-Pakete; es gelten dann nur noch die eingebauten Regeln.
pub fn reset(paths: &DataPaths) -> UpdateResult<()> {
    let store = FeedStore::new(paths);
    let _lock = store.lock()?;
    store.reset();
    Ok(())
}
