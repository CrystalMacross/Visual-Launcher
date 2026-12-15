//! Veröffentlichen: aus Regel- und Hash-Dateien ein signiertes Update-Paket bauen und prüfen.
//!
//! ```text
//! eingabe/                       ausgabe/  (auf einen Webserver, USB-Stick … legen)
//!   regeln.json           ──▶      manifest.json   (Liste aller Dateien mit SHA-256)
//!   hashes-20261215.hashes         manifest.sig    (Ed25519-Signatur über manifest.json)
//!                                  regeln.json.gz, hashes-20261215.hashes.gz
//! ```
//!
//! Der geheime Schlüssel verlässt nie den Rechner des Veröffentlichers; Clients kennen nur den
//! öffentlichen Schlüssel.

use std::io::Write;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use ed25519_dalek::SigningKey;

use super::crypto::{self, TrustStore, TrustedKey};
use super::error::{UpdateError, UpdateResult};
use super::manifest::{
    Compression, MANIFEST_FILE, MANIFEST_FORMAT, MAX_FILE_RAW, MAX_FILES, Manifest, ManifestFile, PackKind, SIGNATURE_FILE, is_safe_name, version_for,
};
use super::source::{DirSource, Source, read_limited};
use super::updater::unpack_bytes;
use crate::hashing;
use crate::journal::now_ts;
use crate::paths::write_atomic;
use crate::signatures::{SignatureDbBuilder, parse_hash_list};

/// Dateien unter dieser Größe werden nicht komprimiert.
const MIN_COMPRESS: usize = 1024;

#[derive(Debug, Clone)]
pub struct PackOptions {
    pub name: String,
    pub channel: String,
    /// Fehlt sie, wird `JJJJMMTT01` bzw. die nächste freie Nummer des Tages genommen.
    pub version: Option<u64>,
    /// So lange gilt das Paket für neue Installationen (Schutz vor eingefrorenen Quellen).
    pub valid_days: u32,
    /// Kleinste Sentinel-Version, die das Paket versteht; leer = keine Einschränkung.
    pub min_engine: String,
    pub notes: String,
    /// Unix-Sekunden; für Tests einstellbar.
    pub now: i64,
}

impl Default for PackOptions {
    fn default() -> Self {
        PackOptions {
            name: "Sentinel Signaturen".into(),
            channel: "stable".into(),
            version: None,
            valid_days: 14,
            min_engine: String::new(),
            notes: String::new(),
            now: now_ts(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PackReport {
    pub manifest: Manifest,
    /// Neu geschriebene Dateien (ohne Manifest).
    pub written: Vec<String>,
    /// Veraltete Dateien, die aus der Ausgabe entfernt wurden.
    pub removed: Vec<String>,
    pub key_id: String,
}

/// Prüft den Inhalt einer Datei so streng, wie es ein Veröffentlicher will: Fehler statt Warnungen.
pub(crate) fn check_content(name: &str, kind: PackKind, raw: &[u8]) -> UpdateResult<()> {
    let text = std::str::from_utf8(raw).map_err(|_| UpdateError::Other(format!("„{name}“ ist kein UTF-8-Text")))?;
    match kind {
        PackKind::Rules => {
            let mut b = SignatureDbBuilder::new();
            b.add_json(name, text).map_err(|e| UpdateError::Other(e.to_string()))?;
            let db = b.build();
            let info = db.info();
            if !info.warnings.is_empty() {
                return Err(UpdateError::Other(format!("„{name}“ enthält fehlerhafte Einträge: {}", info.warnings.join("; "))));
            }
            if info.rule_count + info.hash_count + info.allow_count == 0 {
                return Err(UpdateError::Other(format!("„{name}“ enthält keine Regeln, Hashes oder Freigaben")));
            }
        }
        PackKind::Hashes => {
            if parse_hash_list(text).hashes.is_empty() {
                return Err(UpdateError::Other(format!("„{name}“ enthält keine gültigen SHA-256-Hashes")));
            }
        }
    }
    Ok(())
}

fn gzip(raw: &[u8]) -> Vec<u8> {
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    // Schreiben in einen Vec kann nicht fehlschlagen.
    let _ = enc.write_all(raw);
    enc.finish().unwrap_or_default()
}

/// Baut das Paket aus allen `*.json` (Regeln) und `*.hashes` (Hash-Listen) in `input`.
pub fn build_pack(input: &Path, out: &Path, key: &SigningKey, opts: &PackOptions) -> UpdateResult<PackReport> {
    let mut entries: Vec<_> =
        std::fs::read_dir(input).map_err(|e| UpdateError::io(input, e))?.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_file()).collect();
    entries.sort();

    struct Item {
        name: String,
        kind: PackKind,
        raw: Vec<u8>,
    }
    let mut items = Vec::new();
    for path in entries {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let kind = match name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).as_deref() {
            Some("json") => PackKind::Rules,
            Some("hashes") => PackKind::Hashes,
            _ => continue,
        };
        if !is_safe_name(&name) {
            return Err(UpdateError::Other(format!(
                "Dateiname „{name}“ ist nicht erlaubt (nur A–Z, a–z, 0–9, Punkt, Unterstrich, Bindestrich; kein Punkt am Anfang)"
            )));
        }
        let meta = std::fs::metadata(&path).map_err(|e| UpdateError::io(&path, e))?;
        if meta.len() > MAX_FILE_RAW {
            return Err(UpdateError::TooLarge(name));
        }
        let raw = std::fs::read(&path).map_err(|e| UpdateError::io(&path, e))?;
        check_content(&name, kind, &raw)?;
        items.push(Item { name, kind, raw });
    }
    if items.is_empty() {
        return Err(UpdateError::Other(format!("Im Ordner „{}“ liegen keine *.json- oder *.hashes-Dateien", input.display())));
    }
    if items.len() > MAX_FILES {
        return Err(UpdateError::Other(format!("Zu viele Dateien ({}, erlaubt sind {MAX_FILES})", items.len())));
    }

    std::fs::create_dir_all(out).map_err(|e| UpdateError::io(out, e))?;
    let previous: Option<Manifest> = std::fs::read(out.join(MANIFEST_FILE)).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let version = match opts.version {
        Some(v) => v,
        None => {
            let base = version_for(opts.now, 1);
            match &previous {
                Some(m) if m.version >= base => {
                    if m.version % 100 >= 99 {
                        return Err(UpdateError::Other("Mehr als 99 Veröffentlichungen an einem Tag".into()));
                    }
                    m.version + 1
                }
                _ => base,
            }
        }
    };

    let mut files = Vec::new();
    let mut written = Vec::new();
    for item in &items {
        let raw_sha = hashing::to_hex(&hashing::sha256(&item.raw));
        let (stored, compression) = if item.raw.len() >= MIN_COMPRESS {
            let gz = gzip(&item.raw);
            if !gz.is_empty() && gz.len() < item.raw.len() { (gz, Compression::Gzip) } else { (item.raw.clone(), Compression::None) }
        } else {
            (item.raw.clone(), Compression::None)
        };
        let entry = ManifestFile {
            name: item.name.clone(),
            kind: item.kind,
            sha256: hashing::to_hex(&hashing::sha256(&stored)),
            size: stored.len() as u64,
            compression,
            raw_sha256: raw_sha,
            raw_size: item.raw.len() as u64,
        };
        let target = out.join(entry.remote_path());
        let unchanged = std::fs::read(&target).map(|existing| existing == stored).unwrap_or(false);
        if !unchanged {
            write_atomic(&target, &stored).map_err(|e| UpdateError::io(&target, e))?;
            written.push(entry.remote_path());
        }
        files.push(entry);
    }

    let manifest = Manifest {
        format: MANIFEST_FORMAT,
        name: opts.name.clone(),
        channel: opts.channel.clone(),
        version,
        created: opts.now,
        valid_until: (opts.valid_days > 0).then(|| opts.now + i64::from(opts.valid_days) * 86_400),
        min_engine: opts.min_engine.clone(),
        notes: opts.notes.clone(),
        files,
    };
    manifest.validate()?;
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)?;
    let signature = serde_json::to_vec_pretty(&crypto::sign_manifest(key, &manifest_bytes))?;
    // Manifest zuletzt: Clients sehen nie ein Manifest, dessen Dateien noch fehlen.
    write_atomic(&out.join(MANIFEST_FILE), &manifest_bytes).map_err(|e| UpdateError::io(out.join(MANIFEST_FILE), e))?;
    write_atomic(&out.join(SIGNATURE_FILE), &signature).map_err(|e| UpdateError::io(out.join(SIGNATURE_FILE), e))?;

    // Dateien des vorigen Pakets, die nicht mehr dazugehören, aufräumen.
    let mut removed = Vec::new();
    if let Some(old) = previous.filter(|m| m.validate().is_ok()) {
        for f in &old.files {
            if !manifest.files.iter().any(|n| n.remote_path() == f.remote_path()) {
                let path = out.join(f.remote_path());
                if std::fs::remove_file(&path).is_ok() {
                    removed.push(f.remote_path());
                }
            }
        }
    }
    Ok(PackReport { manifest, written, removed, key_id: crypto::key_id(&key.verifying_key()) })
}

#[derive(Debug, Clone)]
pub struct VerifiedPack {
    pub manifest: Manifest,
    pub key: TrustedKey,
    pub raw_bytes: u64,
}

/// Prüft ein Paket vollständig, so wie ein Client es prüfen würde (Signatur, Prüfsummen, Entpacken,
/// Inhalt) – für die Qualitätssicherung vor dem Veröffentlichen.
pub fn verify_pack(dir: &Path, trust: &TrustStore) -> UpdateResult<VerifiedPack> {
    let source = DirSource::new(dir);
    let cancel = AtomicBool::new(false);
    let manifest_bytes = read_limited(source.open(MANIFEST_FILE)?, super::manifest::MAX_MANIFEST_BYTES as u64, MANIFEST_FILE, &cancel)?;
    let sig_bytes = read_limited(source.open(SIGNATURE_FILE)?, 4096, SIGNATURE_FILE, &cancel)?;
    let key = crypto::verify_manifest(trust, &manifest_bytes, &sig_bytes)?.clone();
    let manifest = Manifest::parse(&manifest_bytes)?;
    manifest.check_engine()?;
    manifest.check_freshness(now_ts())?;
    let mut raw_bytes = 0;
    for f in &manifest.files {
        let stored = read_limited(source.open(&f.remote_path())?, f.size, &f.name, &cancel)?;
        let raw = unpack_bytes(&stored, f)?;
        check_content(&f.name, f.kind, &raw)?;
        raw_bytes += raw.len() as u64;
    }
    Ok(VerifiedPack { manifest, key, raw_bytes })
}
