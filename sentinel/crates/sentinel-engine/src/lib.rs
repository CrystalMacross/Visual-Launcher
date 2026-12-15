//! # Sentinel Engine
//!
//! Plattformunabhängiger Scan-Kern des Sentinel-Antivirus-Prototyps.
//!
//! Schichten (siehe `docs/ANTIVIRUS_PLAN.md`):
//! 1. **Hash-Signaturen** – SHA-256-Listen bekannter Schadsoftware ([`signatures`]).
//! 2. **Muster-Regeln** – Mehrstring-Regeln mit Wildcards, Aho-Corasick-beschleunigt ([`signatures`]).
//! 3. **Heuristik** – statische Analyse von PE/ELF, Skripten, Office-Makros, PDF, LNK ([`heuristics`]).
//! 4. **Archive** – ZIP/OOXML mit Zip-Bomb-Schutz ([`engine`]).
//! 5. **Quarantäne** – verschlüsselte Isolierung mit Wiederherstellung ([`quarantine`]).
//! 6. **Echtzeitschutz** – Dateisystem-Überwachung im User-Mode ([`realtime`]).
//!
//! Die Engine enthält bewusst keine UI-Abhängigkeiten, damit GUI, CLI und Tests
//! denselben Code benutzen.

mod archive;
mod b64;
pub mod config;
pub mod engine;
pub mod error;
pub mod filetype;
pub mod hashing;
pub mod heuristics;
pub mod journal;
pub mod paths;
pub mod quarantine;
pub mod realtime;
pub mod scanner;
pub mod signatures;
pub mod targets;
pub mod testfiles;
pub mod types;
pub mod update;

pub use config::{Sensitivity, Settings};
pub use engine::{Engine, FileOutcome, FileStatus};
pub use error::{Error, Result};
pub use paths::DataPaths;
pub use quarantine::{Quarantine, QuarantineItem};
pub use scanner::{ScanEvent, ScanHandle, ScanProgress, ScanRequest, ScanStage, ScanStatus, ScanSummary};
pub use signatures::SignatureDb;
pub use types::{Category, Detection, DetectionSource, ScanKind, Verdict};

/// Produktname und Version für UI/CLI.
pub const PRODUCT_NAME: &str = "Sentinel";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
