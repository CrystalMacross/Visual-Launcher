use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Bewertung einer Datei. Die Reihenfolge ist relevant (`Clean < Suspicious < Malicious`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    #[default]
    Clean,
    Suspicious,
    Malicious,
}

impl Verdict {
    pub fn label(self) -> &'static str {
        match self {
            Verdict::Clean => "Sauber",
            Verdict::Suspicious => "Verdächtig",
            Verdict::Malicious => "Schädlich",
        }
    }
}

/// Bedrohungskategorie (für Anzeige und Richtlinien, z. B. PUP-Schalter).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Test,
    Trojan,
    Ransomware,
    Backdoor,
    Downloader,
    Dropper,
    Miner,
    Worm,
    Exploit,
    Macro,
    Script,
    Webshell,
    HackTool,
    Pup,
    Packed,
    #[default]
    Generic,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Category::Test => "Testdatei",
            Category::Trojan => "Trojaner",
            Category::Ransomware => "Ransomware",
            Category::Backdoor => "Backdoor",
            Category::Downloader => "Downloader",
            Category::Dropper => "Dropper",
            Category::Miner => "Kryptominer",
            Category::Worm => "Wurm",
            Category::Exploit => "Exploit",
            Category::Macro => "Makro-Malware",
            Category::Script => "Schadskript",
            Category::Webshell => "Webshell",
            Category::HackTool => "Hacking-Werkzeug",
            Category::Pup => "Unerwünschtes Programm",
            Category::Packed => "Gepackte Datei",
            Category::Generic => "Generisch",
        }
    }

    /// Kategorien, die der Schalter „Unerwünschte Programme erkennen“ steuert.
    pub fn is_pup_like(self) -> bool {
        matches!(self, Category::Pup | Category::HackTool)
    }
}

/// Welche Schicht hat die Erkennung ausgelöst?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DetectionSource {
    Hash,
    Signature,
    Heuristic,
}

impl DetectionSource {
    pub fn label(self) -> &'static str {
        match self {
            DetectionSource::Hash => "Hash-Signatur",
            DetectionSource::Signature => "Muster-Regel",
            DetectionSource::Heuristic => "Heuristik",
        }
    }
}

/// Ein Fund. Bei Funden in Archiven zeigt `path` auf das Archiv und `inner_path` auf den Eintrag.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Detection {
    pub path: PathBuf,
    pub inner_path: Option<String>,
    pub name: String,
    pub category: Category,
    pub verdict: Verdict,
    pub source: DetectionSource,
    /// Heuristik-Wert (0 bei Signaturfunden).
    pub score: u32,
    pub reasons: Vec<String>,
    pub sha256: String,
    pub size: u64,
}

impl Detection {
    pub fn display_path(&self) -> String {
        match &self.inner_path {
            Some(inner) => format!("{} › {}", self.path.display(), inner),
            None => self.path.display().to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScanKind {
    Quick,
    Full,
    Custom,
}

impl ScanKind {
    pub fn label(self) -> &'static str {
        match self {
            ScanKind::Quick => "Schnellscan",
            ScanKind::Full => "Vollständiger Scan",
            ScanKind::Custom => "Benutzerdefinierter Scan",
        }
    }
}
