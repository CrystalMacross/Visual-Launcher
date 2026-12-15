use std::path::{Path, PathBuf};

/// Alle persistenten Pfade der Anwendung. `SENTINEL_DATA_DIR` überschreibt den Standardort
/// (praktisch für portable Installationen und Tests).
#[derive(Debug, Clone)]
pub struct DataPaths {
    root: PathBuf,
}

impl DataPaths {
    pub fn default_location() -> Self {
        let root = std::env::var_os("SENTINEL_DATA_DIR")
            .map(PathBuf::from)
            .or_else(|| dirs::data_local_dir().map(|d| d.join("Sentinel")))
            .unwrap_or_else(|| std::env::temp_dir().join("Sentinel"));
        Self { root }
    }

    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn ensure(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.root)
    }

    pub fn config_file(&self) -> PathBuf {
        self.root.join("config.json")
    }

    pub fn quarantine_dir(&self) -> PathBuf {
        self.root.join("quarantine")
    }

    /// Hier abgelegte `*.json`-Regeldateien und `*.hashes`-Listen werden zusätzlich geladen.
    pub fn signatures_dir(&self) -> PathBuf {
        self.root.join("signatures")
    }

    pub fn journal_file(&self) -> PathBuf {
        self.root.join("journal.jsonl")
    }

    pub fn state_file(&self) -> PathBuf {
        self.root.join("state.json")
    }

    /// Signatur-Updates (`current/`, `previous/`, `external/`, `state.json`), siehe [`crate::update`].
    pub fn feed_dir(&self) -> PathBuf {
        self.root.join("feed")
    }

    /// Vom Anwender hinzugefügte Schlüssel für Update-Signaturen.
    pub fn trusted_keys_file(&self) -> PathBuf {
        self.root.join("trusted_keys.json")
    }
}

/// Schreibt atomar: erst in eine Nachbardatei, dann umbenennen.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}
