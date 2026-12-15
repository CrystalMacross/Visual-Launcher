//! Der Scan-Kern: verbindet Hash-Signaturen, Muster-Regeln, Heuristik und Archiv-Scan.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::archive::{Budget, MAX_DEPTH};
use crate::config::Settings;
use crate::filetype::{self, FileKind};
use crate::hashing::{self, Sha256Bytes};
use crate::heuristics::{self, Finding};
use crate::signatures::SignatureDb;
use crate::types::{Category, Detection, DetectionSource, Verdict};

/// Bei Dateien über dem Limit werden nur Anfang und Ende untersucht.
const HEAD_SAMPLE: u64 = 16 * 1024 * 1024;
const TAIL_SAMPLE: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileStatus {
    Scanned,
    /// Zu groß für einen vollständigen Scan – Anfang und Ende wurden geprüft.
    Partial,
    Excluded,
    NotRegular,
    Error(String),
}

#[derive(Debug, Clone)]
pub struct FileOutcome {
    pub path: PathBuf,
    pub size: u64,
    pub status: FileStatus,
    pub detections: Vec<Detection>,
}

/// Zustand für den Scan einer einzelnen (äußeren) Datei samt Archivinhalt.
pub(crate) struct Walk<'a> {
    pub path: &'a Path,
    pub budget: Budget,
    pub detections: Vec<Detection>,
}

pub struct Engine {
    pub(crate) db: Arc<SignatureDb>,
    pub(crate) settings: Settings,
    allow: HashSet<Sha256Bytes>,
    /// Das eigene Programm wird nie gemeldet oder isoliert.
    self_exe: Option<PathBuf>,
}

impl Engine {
    pub fn new(db: Arc<SignatureDb>, settings: Settings) -> Self {
        let mut allow: HashSet<Sha256Bytes> = settings.allowed_hashes.iter().filter_map(|h| hashing::parse_sha256(h)).collect();
        // Die Allowlist der Datenbank ist nur über `is_allowed` zugänglich; wir prüfen beide.
        allow.shrink_to_fit();
        let self_exe = std::env::current_exe().ok().and_then(|p| p.canonicalize().ok());
        Engine { db, settings, allow, self_exe }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn db(&self) -> &SignatureDb {
        &self.db
    }

    fn is_self(&self, path: &Path) -> bool {
        match &self.self_exe {
            Some(exe) => path.file_name() == exe.file_name() && path.canonicalize().ok().as_ref() == Some(exe),
            None => false,
        }
    }

    fn is_allowed(&self, digest: &Sha256Bytes) -> bool {
        self.allow.contains(digest) || self.db.is_allowed(digest)
    }

    /// Scannt eine Datei auf der Festplatte. Fehler beim Parsen (auch Panics) werden abgefangen,
    /// damit eine präparierte Datei nie den ganzen Scan abstürzen lässt.
    pub fn scan_file(&self, path: &Path) -> FileOutcome {
        match catch_unwind(AssertUnwindSafe(|| self.scan_file_inner(path))) {
            Ok(outcome) => outcome,
            Err(_) => FileOutcome {
                path: path.to_path_buf(),
                size: 0,
                status: FileStatus::Error("Interner Fehler beim Analysieren der Datei".into()),
                detections: Vec::new(),
            },
        }
    }

    fn scan_file_inner(&self, path: &Path) -> FileOutcome {
        let outcome = |size: u64, status: FileStatus, detections: Vec<Detection>| FileOutcome { path: path.to_path_buf(), size, status, detections };
        let meta = match std::fs::symlink_metadata(path) {
            Ok(m) => m,
            Err(e) => return outcome(0, FileStatus::Error(e.to_string()), Vec::new()),
        };
        if !meta.file_type().is_file() {
            return outcome(0, FileStatus::NotRegular, Vec::new());
        }
        if self.settings.is_excluded(path) || self.is_self(path) {
            return outcome(meta.len(), FileStatus::Excluded, Vec::new());
        }
        let size = meta.len();
        if size == 0 {
            return outcome(0, FileStatus::Scanned, Vec::new());
        }
        let (data, partial) = match read_sample(path, size, self.settings.max_file_size()) {
            Ok(v) => v,
            Err(e) => return outcome(size, FileStatus::Error(e.to_string()), Vec::new()),
        };

        let mut walk = Walk { path, budget: Budget::default(), detections: Vec::new() };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        self.analyze(&mut walk, None, &name, &data, size, partial, 0);
        let detections = self.finalize(walk.detections);
        outcome(size, if partial { FileStatus::Partial } else { FileStatus::Scanned }, detections)
    }

    /// Scannt einen Puffer (praktisch für Tests und für Inhalte, die nicht auf der Platte liegen).
    pub fn scan_bytes(&self, name: &str, data: &[u8]) -> Vec<Detection> {
        let path = PathBuf::from(name);
        let mut walk = Walk { path: &path, budget: Budget::default(), detections: Vec::new() };
        self.analyze(&mut walk, None, name, data, data.len() as u64, false, 0);
        self.finalize(walk.detections)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn analyze(&self, w: &mut Walk, inner: Option<&str>, name: &str, data: &[u8], real_size: u64, partial: bool, depth: u32) {
        let digest = hashing::sha256(data);
        if self.is_allowed(&digest) {
            return;
        }
        let hex = hashing::to_hex(&digest);
        let base = filetype::base_name(name);

        if !partial && let Some(hit) = self.db.lookup_hash(&digest) {
            w.detections.push(make_detection(
                w.path,
                inner,
                &hit.name,
                hit.category,
                hit.verdict,
                DetectionSource::Hash,
                0,
                vec!["Der SHA-256-Hash steht in der Signaturdatenbank".to_string()],
                &hex,
                real_size,
            ));
            return;
        }

        let kind = filetype::detect(base, data);

        for m in self.db.scan(data, kind, real_size) {
            let reasons = if m.description.is_empty() { Vec::new() } else { vec![m.description.clone()] };
            w.detections.push(make_detection(w.path, inner, &m.name, m.category, m.verdict, DetectionSource::Signature, 0, reasons, &hex, real_size));
        }

        let mut findings: Vec<Finding> = Vec::new();
        if self.settings.heuristics {
            let ctx = heuristics::Context { file_name: base, ext: filetype::extension(base), kind, size: real_size };
            findings = heuristics::analyze(&ctx, data);
        }

        if kind == FileKind::Zip && self.settings.scan_archives && !partial && depth < MAX_DEPTH {
            let ext = filetype::extension(base);
            let archive_findings = self.scan_zip(w, inner, &ext, data, depth);
            if self.settings.heuristics {
                findings.extend(archive_findings);
            }
        }

        if let Some(det) = self.heuristic_detection(w.path, inner, findings, &hex, real_size) {
            w.detections.push(det);
        }
    }

    fn heuristic_detection(&self, path: &Path, inner: Option<&str>, mut findings: Vec<Finding>, sha: &str, size: u64) -> Option<Detection> {
        let total = findings.iter().map(|f| f.score).sum::<i32>().max(0) as u32;
        let (suspicious_at, malicious_at) = self.settings.sensitivity.thresholds();
        if total < suspicious_at {
            return None;
        }
        findings.sort_by_key(|f| std::cmp::Reverse(f.score));
        let top = &findings[0];
        let category = findings.iter().filter(|f| f.score > 0).find_map(|f| f.category).unwrap_or(Category::Generic);
        let verdict = if total >= malicious_at { Verdict::Malicious } else { Verdict::Suspicious };
        let mut reasons: Vec<String> = findings.iter().filter(|f| f.score > 0).take(6).map(|f| format!("{} (+{})", f.message, f.score)).collect();
        if let Some(signed) = findings.iter().find(|f| f.score < 0) {
            reasons.push(format!("{} ({})", signed.message, signed.score));
        }
        reasons.push(format!("Heuristik-Wert {total} (verdächtig ab {suspicious_at}, schädlich ab {malicious_at})"));
        Some(make_detection(
            path,
            inner,
            &heuristics::detection_name(top.id),
            category,
            verdict,
            DetectionSource::Heuristic,
            total,
            reasons,
            sha,
            size,
        ))
    }

    /// PUP-Filter anwenden und je Fundort nur den stärksten Treffer behalten.
    fn finalize(&self, mut dets: Vec<Detection>) -> Vec<Detection> {
        if !self.settings.detect_pup {
            dets.retain(|d| !d.category.is_pup_like());
        }
        let rank = |d: &Detection| {
            let src = match d.source {
                DetectionSource::Hash => 3,
                DetectionSource::Signature => 2,
                DetectionSource::Heuristic => 1,
            };
            (d.verdict, src, d.score)
        };
        let mut order: Vec<Option<String>> = Vec::new();
        let mut best: HashMap<Option<String>, Detection> = HashMap::new();
        let mut others: HashMap<Option<String>, Vec<String>> = HashMap::new();
        for d in dets {
            let key = d.inner_path.clone();
            match best.get(&key) {
                None => {
                    order.push(key.clone());
                    best.insert(key, d);
                }
                Some(cur) if rank(&d) > rank(cur) => {
                    let old = best.insert(key.clone(), d).expect("vorhanden");
                    others.entry(key).or_default().push(old.name);
                }
                Some(_) => others.entry(key).or_default().push(d.name),
            }
        }
        order
            .into_iter()
            .filter_map(|k| {
                let mut d = best.remove(&k)?;
                if let Some(extra) = others.remove(&k) {
                    let mut extra: Vec<String> = extra.into_iter().filter(|n| *n != d.name).collect();
                    extra.sort();
                    extra.dedup();
                    if !extra.is_empty() {
                        d.reasons.push(format!("Weitere Treffer: {}", extra.join(", ")));
                    }
                }
                Some(d)
            })
            .collect()
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn make_detection(
    path: &Path,
    inner: Option<&str>,
    name: &str,
    category: Category,
    verdict: Verdict,
    source: DetectionSource,
    score: u32,
    reasons: Vec<String>,
    sha256: &str,
    size: u64,
) -> Detection {
    Detection {
        path: path.to_path_buf(),
        inner_path: inner.map(str::to_string),
        name: name.to_string(),
        category,
        verdict,
        source,
        score,
        reasons,
        sha256: sha256.to_string(),
        size,
    }
}

fn open_for_scan(path: &Path) -> std::io::Result<File> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE: auch Dateien lesen, die andere Prozesse offen haben
        std::fs::OpenOptions::new().read(true).share_mode(7).open(path)
    }
    #[cfg(not(windows))]
    {
        File::open(path)
    }
}

/// Liest die Datei vollständig oder – oberhalb von `max` – nur Anfang und Ende.
fn read_sample(path: &Path, size: u64, max: u64) -> std::io::Result<(Vec<u8>, bool)> {
    let mut file = open_for_scan(path)?;
    if size <= max {
        let mut buf = Vec::with_capacity(size as usize);
        file.by_ref().take(max.saturating_add(1)).read_to_end(&mut buf)?;
        return Ok((buf, false));
    }
    let mut buf = Vec::with_capacity((HEAD_SAMPLE + TAIL_SAMPLE) as usize);
    file.by_ref().take(HEAD_SAMPLE).read_to_end(&mut buf)?;
    file.seek(SeekFrom::Start(size.saturating_sub(TAIL_SAMPLE)))?;
    file.by_ref().take(TAIL_SAMPLE).read_to_end(&mut buf)?;
    Ok((buf, true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testfiles;

    fn engine() -> Engine {
        Engine::new(Arc::new(SignatureDb::builtin()), Settings::default())
    }

    #[test]
    fn eicar_is_detected_via_hash_and_rule() {
        let e = engine();
        let dets = e.scan_bytes("eicar.com", testfiles::eicar().as_bytes());
        assert_eq!(dets.len(), 1);
        assert_eq!(dets[0].category, Category::Test);
        assert_eq!(dets[0].verdict, Verdict::Malicious);
    }

    #[test]
    fn rule_detection_survives_modified_hash() {
        // Mit angehängtem Zeilenumbruch stimmt der Hash nicht mehr, die Regel greift weiterhin.
        let e = engine();
        let mut data = testfiles::eicar().into_bytes();
        data.extend_from_slice(b"\r\n");
        let dets = e.scan_bytes("eicar.txt", &data);
        assert_eq!(dets.len(), 1);
        assert_eq!(dets[0].source, DetectionSource::Signature);
    }

    #[test]
    fn allowlist_wins() {
        let digest = hashing::to_hex(&hashing::sha256(testfiles::eicar().as_bytes()));
        let settings = Settings { allowed_hashes: vec![digest], ..Settings::default() };
        let e = Engine::new(Arc::new(SignatureDb::builtin()), settings);
        assert!(e.scan_bytes("eicar.com", testfiles::eicar().as_bytes()).is_empty());
    }

    #[test]
    fn clean_text_is_clean() {
        let e = engine();
        assert!(e.scan_bytes("hallo.txt", b"Hallo Welt, das ist ein harmloser Text.\n").is_empty());
    }

    #[test]
    fn heuristic_threshold_depends_on_sensitivity() {
        // Doppelte Endung allein: 45 Punkte -> bei „Normal“ (50) unauffällig, bei „Hoch“ (35) verdächtig.
        let data = b"MZ not a real pe, just text";
        let normal = engine();
        assert!(normal.scan_bytes("rechnung.pdf.exe", data).is_empty());
        let high = Engine::new(Arc::new(SignatureDb::builtin()), Settings { sensitivity: crate::config::Sensitivity::High, ..Settings::default() });
        let dets = high.scan_bytes("rechnung.pdf.exe", data);
        assert_eq!(dets.len(), 1);
        assert_eq!(dets[0].source, DetectionSource::Heuristic);
        assert_eq!(dets[0].verdict, Verdict::Suspicious);
    }

    #[test]
    fn file_scan_reads_from_disk_and_skips_non_files() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("t.txt");
        testfiles::write_sentinel_test(&f).unwrap();
        let e = engine();
        let out = e.scan_file(&f);
        assert_eq!(out.status, FileStatus::Scanned);
        assert_eq!(out.detections.len(), 1);
        assert_eq!(e.scan_file(dir.path()).status, FileStatus::NotRegular);
        assert!(matches!(e.scan_file(&dir.path().join("fehlt")).status, FileStatus::Error(_)));
    }

    #[test]
    fn exclusions_are_respected() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("t.txt");
        testfiles::write_sentinel_test(&f).unwrap();
        let settings = Settings { exclusions: vec![dir.path().display().to_string()], ..Settings::default() };
        let e = Engine::new(Arc::new(SignatureDb::builtin()), settings);
        assert_eq!(e.scan_file(&f).status, FileStatus::Excluded);
    }

    #[test]
    fn pup_switch_filters_hacktools() {
        let text = crate::heuristics::util::obf_str!("mimikatz # privilege::debug\nmimikatz # sekurlsa::logonpasswords\n");
        let mut script = text.clone();
        script.push_str(&"x".repeat(200));
        let on = engine();
        assert!(!on.scan_bytes("t.ps1", script.as_bytes()).is_empty());
        let off = Engine::new(Arc::new(SignatureDb::builtin()), Settings { detect_pup: false, ..Settings::default() });
        assert!(off.scan_bytes("t.ps1", script.as_bytes()).is_empty());
    }
}
