//! Das Update-Manifest: die signierte Liste aller Dateien eines Signaturpakets.
//!
//! ```json
//! {
//!   "format": 1, "name": "Sentinel Signaturen", "channel": "stable",
//!   "version": 2026121501, "created": 1781000000, "valid_until": 1782200000,
//!   "min_engine": "0.1.0", "notes": "…",
//!   "files": [ {
//!     "name": "hashes-20261215.hashes", "kind": "hashes", "compression": "gzip",
//!     "sha256": "…der gespeicherten (komprimierten) Datei…", "size": 123,
//!     "raw_sha256": "…der entpackten Datei…", "raw_size": 456
//!   } ]
//! }
//! ```
//!
//! `version` ist `JJJJMMTTNN` (Datum plus laufende Nummer) und muss streng steigen. Bei
//! `compression: "gzip"` liegt die Datei in der Quelle als `<name>.gz`.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::error::{UpdateError, UpdateResult};
use crate::hashing;

pub const MANIFEST_FORMAT: u32 = 1;
pub const MANIFEST_FILE: &str = "manifest.json";
pub const SIGNATURE_FILE: &str = "manifest.sig";

pub const MAX_MANIFEST_BYTES: usize = 1 << 20;
pub const MAX_FILES: usize = 256;
/// Obergrenzen gegen Platten- und Speicherfresser (auch bei gültiger Signatur, falls ein Fehler passiert).
pub const MAX_FILE_STORED: u64 = 128 << 20;
pub const MAX_FILE_RAW: u64 = 256 << 20;
pub const MAX_TOTAL_STORED: u64 = 384 << 20;
pub const MAX_TOTAL_RAW: u64 = 768 << 20;
/// So weit darf `created` in der Zukunft liegen (falsch gehende Uhren des Veröffentlichers).
const MAX_FUTURE_SKEW: i64 = 2 * 86_400;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackKind {
    /// JSON-Regeldatei (Hashes, Muster-Regeln, Freigaben).
    Rules,
    /// Textliste mit SHA-256-Hashes.
    Hashes,
}

impl PackKind {
    pub fn extension(self) -> &'static str {
        match self {
            PackKind::Rules => ".json",
            PackKind::Hashes => ".hashes",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Compression {
    #[default]
    None,
    Gzip,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestFile {
    /// Dateiname im Installationsordner (ohne `.gz`).
    pub name: String,
    pub kind: PackKind,
    /// SHA-256 der Datei, so wie sie in der Quelle liegt.
    pub sha256: String,
    pub size: u64,
    #[serde(default)]
    pub compression: Compression,
    /// SHA-256 der entpackten Datei.
    pub raw_sha256: String,
    pub raw_size: u64,
}

impl ManifestFile {
    /// Pfad in der Update-Quelle.
    pub fn remote_path(&self) -> String {
        match self.compression {
            Compression::None => self.name.clone(),
            Compression::Gzip => format!("{}.gz", self.name),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    pub name: String,
    #[serde(default = "default_channel")]
    pub channel: String,
    pub version: u64,
    /// Unix-Sekunden.
    pub created: i64,
    /// Danach gilt das Paket als abgelaufen und wird nicht mehr neu installiert (Schutz vor
    /// eingefrorenen Quellen). Bereits installierte Pakete bleiben nutzbar.
    #[serde(default)]
    pub valid_until: Option<i64>,
    /// Kleinste Sentinel-Version, die dieses Paket versteht (`x.y.z`).
    #[serde(default)]
    pub min_engine: String,
    #[serde(default)]
    pub notes: String,
    pub files: Vec<ManifestFile>,
}

fn default_channel() -> String {
    "stable".to_string()
}

impl Manifest {
    /// Liest und prüft ein Manifest. **Nur nach erfolgreicher Signaturprüfung aufrufen.**
    pub fn parse(bytes: &[u8]) -> UpdateResult<Manifest> {
        if bytes.len() > MAX_MANIFEST_BYTES {
            return Err(UpdateError::BadManifest("Manifest ist zu groß".into()));
        }
        let manifest: Manifest = serde_json::from_slice(bytes)?;
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn validate(&self) -> UpdateResult<()> {
        let bad = |m: String| Err(UpdateError::BadManifest(m));
        if self.format != MANIFEST_FORMAT {
            return bad(format!("Formatversion {} wird nicht unterstützt", self.format));
        }
        if self.name.is_empty() || self.name.len() > 80 || self.name.chars().any(char::is_control) {
            return bad("ungültiger Name".into());
        }
        if self.channel.is_empty()
            || self.channel.len() > 32
            || !self.channel.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_' || b == b'.')
        {
            return bad("ungültiger Kanal".into());
        }
        if self.version == 0 {
            return bad("Version fehlt".into());
        }
        if self.notes.len() > 4096 {
            return bad("Hinweistext ist zu lang".into());
        }
        if !self.min_engine.is_empty() && parse_version(&self.min_engine).is_none() {
            return bad(format!("ungültige min_engine „{}“", self.min_engine));
        }
        if self.files.len() > MAX_FILES {
            return bad(format!("mehr als {MAX_FILES} Dateien"));
        }
        let (mut stored, mut raw) = (0u64, 0u64);
        let mut seen = HashSet::new();
        for f in &self.files {
            if !is_safe_name(&f.name) {
                return bad(format!("unzulässiger Dateiname „{}“", f.name));
            }
            if !f.name.ends_with(f.kind.extension()) {
                return bad(format!("„{}“ passt nicht zur Art {:?}", f.name, f.kind));
            }
            if !seen.insert(f.name.to_ascii_lowercase()) {
                return bad(format!("Datei „{}“ kommt doppelt vor", f.name));
            }
            if hashing::parse_sha256(&f.sha256).is_none() || hashing::parse_sha256(&f.raw_sha256).is_none() {
                return bad(format!("ungültige Prüfsumme bei „{}“", f.name));
            }
            if f.size > MAX_FILE_STORED || f.raw_size > MAX_FILE_RAW {
                return Err(UpdateError::TooLarge(f.name.clone()));
            }
            if f.compression == Compression::None && (f.size != f.raw_size || f.sha256 != f.raw_sha256) {
                return bad(format!("„{}“ ist unkomprimiert, Größe/Prüfsumme weichen aber ab", f.name));
            }
            stored += f.size;
            raw += f.raw_size;
        }
        if stored > MAX_TOTAL_STORED || raw > MAX_TOTAL_RAW {
            return bad("das Paket ist insgesamt zu groß".into());
        }
        Ok(())
    }

    /// Abgelaufen oder aus der Zukunft? (`now` = Unix-Sekunden)
    pub fn check_freshness(&self, now: i64) -> UpdateResult<()> {
        if self.created > now + MAX_FUTURE_SKEW {
            return Err(UpdateError::BadManifest("das Paket ist datiert in der Zukunft – stimmt die Systemzeit?".into()));
        }
        if let Some(until) = self.valid_until
            && until < now
        {
            return Err(UpdateError::Expired(crate::journal::format_ts(until)));
        }
        Ok(())
    }

    /// Versteht diese Sentinel-Version das Paket?
    pub fn check_engine(&self) -> UpdateResult<()> {
        if self.min_engine.is_empty() {
            return Ok(());
        }
        let need = parse_version(&self.min_engine).ok_or_else(|| UpdateError::BadManifest("ungültige min_engine".into()))?;
        let have = parse_version(crate::VERSION).unwrap_or((0, 0, 0));
        if need > have { Err(UpdateError::EngineTooOld(self.min_engine.clone())) } else { Ok(()) }
    }

    pub fn file(&self, name: &str) -> Option<&ManifestFile> {
        self.files.iter().find(|f| f.name.eq_ignore_ascii_case(name))
    }

    pub fn total_stored(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }

    pub fn total_raw(&self) -> u64 {
        self.files.iter().map(|f| f.raw_size).sum()
    }
}

/// `x.y.z` (Zusätze wie `-beta` werden ignoriert).
pub fn parse_version(s: &str) -> Option<(u64, u64, u64)> {
    let core = s.trim().split(['-', '+']).next()?;
    let mut it = core.split('.');
    let major = it.next()?.parse().ok()?;
    let minor = it.next().unwrap_or("0").parse().ok()?;
    let patch = it.next().unwrap_or("0").parse().ok()?;
    if it.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

/// Dateinamen, die wir in den Datenordner schreiben: kurz, nur `[A-Za-z0-9._-]`, kein Punkt am
/// Anfang, keine reservierten Windows-Gerätenamen und nie die Manifest-Dateien selbst.
pub fn is_safe_name(name: &str) -> bool {
    if name.is_empty() || name.len() > 64 || name.starts_with('.') || name.contains("..") {
        return false;
    }
    if !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-') {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    if lower == MANIFEST_FILE || lower == SIGNATURE_FILE || lower.ends_with(".gz") || lower.ends_with(".part") {
        return false;
    }
    let stem = lower.split('.').next().unwrap_or("");
    const RESERVED: [&str; 4] = ["con", "prn", "aux", "nul"];
    let is_numbered = |prefix: &str| stem.strip_prefix(prefix).is_some_and(|n| n.len() == 1 && matches!(n.as_bytes()[0], b'1'..=b'9'));
    !(RESERVED.contains(&stem) || is_numbered("com") || is_numbered("lpt"))
}

/// `2026121501` → `2026-12-15 #01`
pub fn format_version(v: u64) -> String {
    if (1_000_000_000..=9_999_999_999).contains(&v) {
        let (date, seq) = (v / 100, v % 100);
        format!("{:04}-{:02}-{:02} #{:02}", date / 10_000, (date / 100) % 100, date % 100, seq)
    } else {
        v.to_string()
    }
}

/// Versionsnummer `JJJJMMTTNN` für den Tag von `ts` (UTC) und die laufende Nummer `seq` (0–99).
pub fn version_for(ts: i64, seq: u32) -> u64 {
    use chrono::Datelike;
    let date = chrono::DateTime::<chrono::Utc>::from_timestamp(ts, 0).unwrap_or_default();
    (date.year() as u64 * 10_000 + u64::from(date.month()) * 100 + u64::from(date.day())) * 100 + u64::from(seq.min(99))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, kind: PackKind) -> ManifestFile {
        let h = hashing::to_hex(&hashing::sha256(name.as_bytes()));
        ManifestFile { name: name.into(), kind, sha256: h.clone(), size: 10, compression: Compression::None, raw_sha256: h, raw_size: 10 }
    }

    fn manifest(files: Vec<ManifestFile>) -> Manifest {
        Manifest {
            format: 1,
            name: "Test".into(),
            channel: "stable".into(),
            version: 2026121501,
            created: 1_000,
            valid_until: None,
            min_engine: String::new(),
            notes: String::new(),
            files,
        }
    }

    #[test]
    fn valid_manifest_roundtrips() {
        let m = manifest(vec![file("rules.json", PackKind::Rules), file("hashes-1.hashes", PackKind::Hashes)]);
        let json = serde_json::to_vec(&m).unwrap();
        let back = Manifest::parse(&json).unwrap();
        assert_eq!(back.files.len(), 2);
        assert!(back.file("RULES.JSON").is_some());
        assert_eq!(back.total_raw(), 20);
    }

    #[test]
    fn rejects_unsafe_names_and_collisions() {
        for bad in [
            "../x.json",
            "a/b.json",
            "a\\b.json",
            ".hidden.json",
            "NUL.json",
            "con.hashes",
            "COM1.json",
            "lpt9.hashes",
            "manifest.json",
            "x.json.gz",
            "a b.json",
            "ü.json",
            "",
        ] {
            assert!(!is_safe_name(bad), "{bad:?} muss abgelehnt werden");
        }
        for good in ["rules.json", "hashes-2026-12-15.hashes", "a_b-c.1.json", "com10.json"] {
            assert!(is_safe_name(good), "{good:?} muss erlaubt sein");
        }
        let dup = manifest(vec![file("a.json", PackKind::Rules), file("A.json", PackKind::Rules)]);
        assert!(dup.validate().is_err(), "Groß-/Kleinschreibung darf nicht kollidieren");
        let wrong_ext = manifest(vec![file("a.hashes", PackKind::Rules)]);
        assert!(wrong_ext.validate().is_err());
    }

    #[test]
    fn rejects_bad_digests_sizes_and_formats() {
        let mut m = manifest(vec![file("a.json", PackKind::Rules)]);
        m.files[0].sha256 = "xyz".into();
        assert!(m.validate().is_err());

        let mut m = manifest(vec![file("a.json", PackKind::Rules)]);
        m.files[0].raw_size = MAX_FILE_RAW + 1;
        m.files[0].size = m.files[0].raw_size;
        assert!(matches!(m.validate(), Err(UpdateError::TooLarge(_))));

        let mut m = manifest(vec![file("a.json", PackKind::Rules)]);
        m.files[0].raw_size = 11; // unkomprimiert, aber Größen weichen ab
        assert!(m.validate().is_err());

        let mut m = manifest(vec![]);
        m.format = 2;
        assert!(m.validate().is_err());
        let mut m = manifest(vec![]);
        m.version = 0;
        assert!(m.validate().is_err());
        let mut m = manifest(vec![]);
        m.channel = "Böse/Kanal".into();
        assert!(m.validate().is_err());
        assert!(Manifest::parse(&vec![b' '; MAX_MANIFEST_BYTES + 1]).is_err());
        assert!(Manifest::parse(b"{}").is_err());
    }

    #[test]
    fn freshness_and_engine_checks() {
        let mut m = manifest(vec![]);
        m.created = 1_000;
        m.valid_until = Some(2_000);
        assert!(m.check_freshness(1_500).is_ok());
        assert!(matches!(m.check_freshness(2_001), Err(UpdateError::Expired(_))));
        m.created = 10_000_000;
        assert!(m.check_freshness(1_500).is_err(), "Zukunft");

        let mut m = manifest(vec![]);
        m.min_engine = "0.0.1".into();
        assert!(m.check_engine().is_ok());
        m.min_engine = "99.0.0".into();
        assert!(matches!(m.check_engine(), Err(UpdateError::EngineTooOld(_))));
        m.min_engine = "kaputt".into();
        assert!(m.validate().is_err());
        assert_eq!(parse_version("1.2.3-beta"), Some((1, 2, 3)));
        assert_eq!(parse_version("2"), Some((2, 0, 0)));
        assert_eq!(parse_version("1.2.3.4"), None);
    }

    #[test]
    fn version_numbers() {
        // 2026-12-15 12:00 UTC
        let ts = chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap().and_hms_opt(12, 0, 0).unwrap().and_utc().timestamp();
        assert_eq!(version_for(ts, 1), 2026121501);
        assert_eq!(version_for(ts, 250), 2026121599);
        assert_eq!(format_version(2026121501), "2026-12-15 #01");
        assert_eq!(format_version(7), "7");
    }
}
