//! Harmlose Testdateien, um die Erkennung vorzuführen und zu testen.
//!
//! Die Zeichenketten werden zur Laufzeit zusammengesetzt, damit Virenscanner auf dem
//! Entwicklerrechner nicht den Quelltext selbst als Fund melden.

use std::path::Path;

/// Die Standard-EICAR-Testdatei (68 Bytes, ohne Zeilenumbruch).
pub fn eicar() -> String {
    ["X5O!P%@AP[4\\PZX54(P^)7CC)7}$", "EICAR", "-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*"].concat()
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
