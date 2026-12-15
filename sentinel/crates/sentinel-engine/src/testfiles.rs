//! Harmlose Testdateien, um die Erkennung vorzuführen und zu testen.
//!
//! Die EICAR-Zeichenfolge liegt im Programm nur verschleiert (zur Compile-Zeit XOR-kodiert, zur Laufzeit
//! entschlüsselt). Zusammengesetzte Teilstücke würden vom Linker wieder zusammengelegt – dann könnten
//! Virenscanner (auch Windows Defender) Sentinel selbst als Testdatei-Fund melden.

use std::path::Path;

use crate::heuristics::util::{deobf, enc};

const EICAR_PLAIN: &str = "X5O!P%@AP[4\\PZX54(P^)7CC)7}$EICAR-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*";
static EICAR_ENC: [u8; EICAR_PLAIN.len()] = enc::<{ EICAR_PLAIN.len() }>(EICAR_PLAIN);

/// Die Standard-EICAR-Testdatei (68 Bytes, ohne Zeilenumbruch).
pub fn eicar() -> String {
    String::from_utf8(deobf(&EICAR_ENC)).unwrap_or_default()
}

/// Eigene Sentinel-Testzeichenfolge.
pub fn sentinel_marker() -> String {
    ["SENTINEL-ANTIVIRUS-", "TEST-FILE-HARMLESS-DEMO"].concat()
}

pub fn write_eicar(path: &Path) -> std::io::Result<()> {
    std::fs::write(path, eicar())
}

pub fn write_sentinel_test(path: &Path) -> std::io::Result<()> {
    std::fs::write(path, format!("{}\nDies ist eine harmlose Testdatei von Sentinel. Sie enthält keinen Schadcode.\n", sentinel_marker()))
}
