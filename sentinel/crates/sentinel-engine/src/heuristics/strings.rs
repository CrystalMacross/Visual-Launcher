//! Verdächtige Zeichenketten in Programmdateien (ASCII und UTF-16, ohne Groß-/Kleinschreibung).

use std::sync::OnceLock;

use super::Finding;
use super::util::{self, Hits, Table, obf_table};
use crate::types::Category;

// Schlüssel haben die Form `gruppe:nr`; so lassen sich je Gruppe die *verschiedenen* Treffer zählen.
obf_table!(
    TABLE,
    [
        ("stratum+tcp://", "miner:pool1"),
        ("stratum+ssl://", "miner:pool2"),
        ("stratum2+tcp://", "miner:pool3"),
        ("minexmr", "miner:pool4"),
        ("nanopool.org", "miner:pool5"),
        ("supportxmr", "miner:pool6"),
        ("cryptonight", "miner:algo1"),
        ("randomx", "miner:algo2"),
        ("--donate-level", "miner:cfg"),
        ("xmrig", "miner:name"),
        ("vssadmin delete shadows", "shadow:1"),
        ("vssadmin.exe delete shadows", "shadow:2"),
        ("wmic shadowcopy delete", "shadow:3"),
        ("delete shadows /all", "shadow:4"),
        ("recoveryenabled no", "shadow:5"),
        ("wbadmin delete catalog", "shadow:6"),
        ("your files have been encrypted", "ransom_phrase:1"),
        ("your files are encrypted", "ransom_phrase:2"),
        ("decrypt your files", "ransom_phrase:3"),
        ("pay the ransom", "ransom_phrase:4"),
        ("decryption key", "ransom_phrase:5"),
        ("recover your files", "ransom_phrase:6"),
        (".onion", "ransom_extra:1"),
        ("bitcoin", "ransom_extra:2"),
        ("tor browser", "ransom_extra:3"),
        ("disablerealtimemonitoring", "defender:1"),
        ("disableantispyware", "defender:2"),
        ("add-mppreference", "defender:3"),
        ("set-mppreference", "defender:4"),
        ("exclusionpath", "defender:5"),
        ("sekurlsa::", "cred:1"),
        ("lsadump::", "cred:2"),
        ("mimikatz", "cred:3"),
        ("sedebugprivilege", "priv:debug"),
        ("currentversion\\run", "persist:run"),
        ("this program cannot be run in dos mode", "dosstub:1"),
        ("nullsoft", "installer:nsis"),
        ("inno setup", "installer:inno"),
        ("installshield", "installer:is"),
        ("wix toolset", "installer:wix"),
        ("self-extracting", "installer:sfx"),
        ("winrar sfx", "installer:sfx2"),
    ]
);

static CELL: OnceLock<Table> = OnceLock::new();

pub fn scan(data: &[u8]) -> Hits {
    util::cached(&CELL, TABLE, true).scan(data)
}

/// Anzahl verschiedener Treffer einer Gruppe (`prefix` z. B. `"miner:"`).
pub fn distinct(hits: &Hits, prefix: &str) -> usize {
    hits.0.keys().filter(|k| k.starts_with(prefix)).count()
}

pub fn analyze_binary(hits: &Hits, out: &mut Vec<Finding>) {
    let miner = distinct(hits, "miner:");
    let has_pool = hits.0.keys().any(|k| k.starts_with("miner:pool"));
    if miner >= 3 {
        out.push(Finding::new(
            "bin.miner",
            55,
            "Enthält mehrere Kryptominer-Kennzeichen (Stratum-Pool, Algorithmus, Konfiguration)",
            Some(Category::Miner),
        ));
    } else if miner == 2 && has_pool {
        out.push(Finding::new("bin.miner", 35, "Enthält Kryptominer-Kennzeichen (Stratum-Pool)", Some(Category::Miner)));
    }

    if distinct(hits, "shadow:") > 0 {
        out.push(Finding::new(
            "bin.shadow_delete",
            35,
            "Enthält Befehle zum Löschen von Schattenkopien/Wiederherstellungspunkten (typisch für Ransomware)",
            Some(Category::Ransomware),
        ));
    }

    let phrases = distinct(hits, "ransom_phrase:");
    let extras = distinct(hits, "ransom_extra:");
    if phrases >= 1 && phrases + extras >= 3 {
        out.push(Finding::new("bin.ransom_note", 45, "Enthält Text einer Lösegeldforderung", Some(Category::Ransomware)));
    }

    if distinct(hits, "defender:") >= 2 {
        out.push(Finding::new("bin.defender_tamper", 25, "Enthält Befehle zum Abschalten oder Umgehen von Windows Defender", None));
    }

    if distinct(hits, "cred:") >= 1 {
        out.push(Finding::new(
            "bin.credential_tool",
            50,
            "Enthält Befehle von Werkzeugen zum Auslesen von Anmeldedaten (Credential-Dumper)",
            Some(Category::HackTool),
        ));
    }
}
