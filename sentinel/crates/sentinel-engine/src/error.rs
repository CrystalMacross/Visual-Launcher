use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("E/A-Fehler bei „{path}“: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Ungültige Signaturdatei „{path}“: {message}")]
    Signature { path: String, message: String },
    #[error("JSON-Fehler: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Quarantäne: {0}")]
    Quarantine(String),
    #[error("{0}")]
    Other(String),
}

impl Error {
    pub fn io(path: impl AsRef<Path>, source: std::io::Error) -> Self {
        Error::Io { path: path.as_ref().to_path_buf(), source }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
