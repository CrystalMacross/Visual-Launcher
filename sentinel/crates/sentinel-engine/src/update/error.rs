use std::path::{Path, PathBuf};

/// Fehler beim Prüfen, Laden und Installieren von Signatur-Updates.
/// Die Meldungen sind für Anwender gedacht und stehen direkt in GUI und CLI.
#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    #[error("Es ist kein Signaturschlüssel eingerichtet – Updates sind deaktiviert. Schlüssel hinzufügen: sentinel-cli update trust <SCHLÜSSEL>")]
    NoTrustedKeys,
    #[error("Update-Quelle nicht erreichbar: {0}")]
    Source(String),
    #[error("Die Update-Quelle liefert keine gültige Signatur: {0}")]
    BadSignature(String),
    #[error("Das Update ist mit dem unbekannten Schlüssel „{0}“ signiert – es wird nicht vertraut")]
    UnknownKey(String),
    #[error("Ungültiges Update-Manifest: {0}")]
    BadManifest(String),
    #[error("Das Update ist abgelaufen (gültig bis {0}) – die Quelle liefert veraltete Daten")]
    Expired(String),
    #[error("Das Update braucht Sentinel {0} oder neuer")]
    EngineTooOld(String),
    #[error("Version {offered} ist älter als die installierte Version {installed} – Rückstufung abgelehnt")]
    Rollback { offered: u64, installed: u64 },
    #[error("Datei „{0}“ stimmt nicht mit dem signierten Manifest überein (Prüfsumme)")]
    HashMismatch(String),
    #[error("Datei „{0}“ ist größer als erlaubt")]
    TooLarge(String),
    #[error("Das Update wurde nicht installiert: {0}")]
    Validation(String),
    #[error("Ein anderes Update läuft bereits")]
    Busy,
    #[error("Abgebrochen")]
    Cancelled,
    #[error("Nichts zum Zurücksetzen vorhanden")]
    NothingToRollBack,
    #[error("E/A-Fehler bei „{path}“: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("{0}")]
    Other(String),
}

impl UpdateError {
    pub fn io(path: impl AsRef<Path>, source: std::io::Error) -> Self {
        UpdateError::Io { path: path.as_ref().to_path_buf(), source }
    }
}

impl From<serde_json::Error> for UpdateError {
    fn from(e: serde_json::Error) -> Self {
        UpdateError::BadManifest(e.to_string())
    }
}

pub type UpdateResult<T> = std::result::Result<T, UpdateError>;
