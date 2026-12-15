use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::paths::write_atomic;

/// Empfindlichkeit der Heuristik: ab welchem Wert eine Datei „verdächtig“ bzw. „schädlich“ ist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Sensitivity {
    Low,
    #[default]
    Normal,
    High,
}

impl Sensitivity {
    /// `(verdächtig ab, schädlich ab)`
    pub fn thresholds(self) -> (u32, u32) {
        match self {
            Sensitivity::Low => (65, 110),
            Sensitivity::Normal => (50, 90),
            Sensitivity::High => (35, 70),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Sensitivity::Low => "Niedrig",
            Sensitivity::Normal => "Normal",
            Sensitivity::High => "Hoch",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub realtime_enabled: bool,
    /// Echtzeitschutz isoliert Funde automatisch.
    pub auto_quarantine: bool,
    pub heuristics: bool,
    pub sensitivity: Sensitivity,
    pub scan_archives: bool,
    /// Erkennung unerwünschter Programme (PUP) und Hacking-Werkzeuge.
    pub detect_pup: bool,
    pub max_file_size_mb: u32,
    /// Pfad-Präfixe, Dateinamen oder `*.endung`.
    pub exclusions: Vec<String>,
    /// SHA-256-Hashes, die nie gemeldet werden („Ausnahme hinzufügen“).
    pub allowed_hashes: Vec<String>,
    /// Leer = Standardordner (Downloads, Desktop, Temp).
    pub watch_dirs: Vec<PathBuf>,
    /// 0 = automatisch.
    pub threads: usize,
    pub reduce_motion: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            realtime_enabled: true,
            auto_quarantine: true,
            heuristics: true,
            sensitivity: Sensitivity::Normal,
            scan_archives: true,
            detect_pup: true,
            max_file_size_mb: 256,
            exclusions: Vec::new(),
            allowed_hashes: Vec::new(),
            watch_dirs: Vec::new(),
            threads: 0,
            reduce_motion: false,
        }
    }
}

impl Settings {
    /// Lädt die Einstellungen; bei fehlender oder defekter Datei werden Standardwerte genutzt.
    pub fn load(path: &Path) -> Settings {
        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
                log::warn!("Einstellungen unlesbar ({e}); verwende Standardwerte");
                Settings::default()
            }),
            Err(_) => Settings::default(),
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let json = serde_json::to_vec_pretty(self)?;
        write_atomic(path, &json).map_err(|e| Error::io(path, e))
    }

    pub fn max_file_size(&self) -> u64 {
        u64::from(self.max_file_size_mb.max(1)) * 1024 * 1024
    }

    pub fn worker_threads(&self) -> usize {
        if self.threads > 0 { self.threads } else { std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).clamp(1, 16) }
    }

    pub fn is_excluded(&self, path: &Path) -> bool {
        if self.exclusions.is_empty() {
            return false;
        }
        let norm = normalize_path(path);
        self.exclusions.iter().any(|ex| exclusion_matches(ex, &norm))
    }
}

fn normalize_path(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    if cfg!(any(windows, target_os = "macos")) { s.to_lowercase() } else { s }
}

fn exclusion_matches(exclusion: &str, norm_path: &str) -> bool {
    let ex = exclusion.trim();
    if ex.is_empty() {
        return false;
    }
    let ex = normalize_path(Path::new(ex));
    let ex = ex.trim_end_matches('/');
    if let Some(ext) = ex.strip_prefix("*.") {
        return norm_path.rsplit('/').next().is_some_and(|name| name.rsplit_once('.').is_some_and(|(_, e)| e == ext));
    }
    if !ex.contains('/') {
        // reiner Name: passt auf jede Pfadkomponente
        return norm_path.split('/').any(|c| c == ex);
    }
    norm_path == ex || norm_path.strip_prefix(ex).is_some_and(|rest| rest.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclusions() {
        let s = Settings { exclusions: vec!["/home/u/build".into(), "*.log".into(), "node_modules".into()], ..Settings::default() };
        assert!(s.is_excluded(Path::new("/home/u/build/a.bin")));
        assert!(s.is_excluded(Path::new("/home/u/build")));
        assert!(!s.is_excluded(Path::new("/home/u/builder/a.bin")));
        assert!(s.is_excluded(Path::new("/x/y/trace.log")));
        assert!(!s.is_excluded(Path::new("/x/y/trace.logx")));
        assert!(s.is_excluded(Path::new("/p/node_modules/q/a.js")));
    }

    #[test]
    fn roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("config.json");
        let s = Settings { sensitivity: Sensitivity::High, ..Settings::default() };
        s.save(&p).unwrap();
        assert_eq!(Settings::load(&p).sensitivity, Sensitivity::High);
        // defekte Datei -> Standardwerte
        std::fs::write(&p, b"{kaputt").unwrap();
        assert_eq!(Settings::load(&p).sensitivity, Sensitivity::Normal);
    }
}
