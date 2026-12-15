//! Protokoll (JSON Lines) und Statistik.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::TimeZone;
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::paths::write_atomic;
use crate::scanner::ScanSummary;
use crate::types::ScanKind;

pub fn now_ts() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// `15.12.2026 14:03` in Ortszeit.
pub fn format_ts(ts: i64) -> String {
    chrono::Local.timestamp_opt(ts, 0).single().map(|t| t.format("%d.%m.%Y %H:%M").to_string()).unwrap_or_else(|| "–".to_string())
}

/// „vor 5 Min.“, „vor 3 Std.“, „vor 2 Tagen“
pub fn format_ago(ts: i64, now: i64) -> String {
    let d = (now - ts).max(0);
    match d {
        0..=59 => "gerade eben".to_string(),
        60..=3599 => format!("vor {} Min.", d / 60),
        3600..=86_399 => format!("vor {} Std.", d / 3600),
        86_400..=172_799 => "vor 1 Tag".to_string(),
        _ => format!("vor {} Tagen", d / 86_400),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JournalKind {
    Info,
    Scan,
    Threat,
    Quarantine,
    Restore,
    Delete,
    Realtime,
    Settings,
    Update,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntry {
    pub ts: i64,
    pub kind: JournalKind,
    pub title: String,
    #[serde(default)]
    pub detail: String,
}

pub struct Journal {
    path: PathBuf,
    lock: Mutex<()>,
}

const MAX_BYTES: u64 = 2 * 1024 * 1024;
const KEEP: usize = 1000;

impl Journal {
    pub fn open(path: impl Into<PathBuf>) -> Self {
        Journal { path: path.into(), lock: Mutex::new(()) }
    }

    pub fn append(&self, kind: JournalKind, title: impl Into<String>, detail: impl Into<String>) {
        self.append_at(now_ts(), kind, title, detail);
    }

    /// Wie [`Journal::append`] mit explizitem Zeitstempel (Demodaten, Import).
    pub fn append_at(&self, ts: i64, kind: JournalKind, title: impl Into<String>, detail: impl Into<String>) {
        let entry = JournalEntry { ts, kind, title: title.into(), detail: detail.into() };
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        if let Err(e) = self.append_locked(&entry) {
            log::warn!("Protokoll konnte nicht geschrieben werden: {e}");
        }
    }

    fn append_locked(&self, entry: &JournalEntry) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        if std::fs::metadata(&self.path).map(|m| m.len() > MAX_BYTES).unwrap_or(false) {
            let keep = self.read_all();
            let skip = keep.len().saturating_sub(KEEP);
            let mut text = String::new();
            for e in &keep[skip..] {
                text.push_str(&serde_json::to_string(e).unwrap_or_default());
                text.push('\n');
            }
            write_atomic(&self.path, text.as_bytes())?;
        }
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&self.path)?;
        writeln!(f, "{}", serde_json::to_string(entry).unwrap_or_default())
    }

    fn read_all(&self) -> Vec<JournalEntry> {
        std::fs::read_to_string(&self.path).map(|t| t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()).unwrap_or_default()
    }

    /// Neueste Einträge zuerst.
    pub fn recent(&self, n: usize) -> Vec<JournalEntry> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut v = self.read_all();
        v.reverse();
        v.truncate(n);
        v
    }

    pub fn clear(&self) {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Zähler und Zeitpunkte für das Dashboard.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    pub total_scans: u64,
    pub total_files_scanned: u64,
    pub total_threats: u64,
    pub last_scan_ts: Option<i64>,
    pub last_scan_kind: Option<ScanKind>,
    pub last_scan_threats: u64,
    pub last_quick_scan_ts: Option<i64>,
    pub last_full_scan_ts: Option<i64>,
}

impl Stats {
    pub fn load(path: &Path) -> Stats {
        std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        write_atomic(path, &serde_json::to_vec_pretty(self)?).map_err(|e| Error::io(path, e))
    }

    pub fn record_scan(&mut self, s: &ScanSummary) {
        self.total_scans += 1;
        self.total_files_scanned += s.files_scanned;
        self.total_threats += s.threats;
        let ts = s.started_at + s.duration.as_secs() as i64;
        self.last_scan_ts = Some(ts);
        self.last_scan_kind = Some(s.kind);
        self.last_scan_threats = s.threats;
        if s.status == crate::scanner::ScanStatus::Completed {
            match s.kind {
                ScanKind::Quick => self.last_quick_scan_ts = Some(ts),
                ScanKind::Full => self.last_full_scan_ts = Some(ts),
                ScanKind::Custom => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_roundtrip_and_order() {
        let dir = tempfile::tempdir().unwrap();
        let j = Journal::open(dir.path().join("j.jsonl"));
        j.append(JournalKind::Info, "eins", "");
        j.append(JournalKind::Threat, "zwei", "Details");
        let r = j.recent(10);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].title, "zwei");
        assert_eq!(j.recent(1).len(), 1);
        j.clear();
        assert!(j.recent(10).is_empty());
    }

    #[test]
    fn ago_formatting() {
        assert_eq!(format_ago(100, 130), "gerade eben");
        assert_eq!(format_ago(0, 600), "vor 10 Min.");
        assert_eq!(format_ago(0, 7300), "vor 2 Std.");
        assert_eq!(format_ago(0, 3 * 86_400 + 5), "vor 3 Tagen");
    }
}
