//! Statische Heuristik: bewertet Dateien anhand struktureller und inhaltlicher Merkmale.
//!
//! Jede Regel liefert einen [`Finding`] mit Punktwert. Die Engine addiert die Werte und
//! vergleicht sie mit den Schwellen der gewählten [`Sensitivity`](crate::Sensitivity).
//! Einzelne Merkmale reichen bewusst nie allein für „schädlich“ – erst Kombinationen
//! (z. B. Packer + beschreibbarer Code-Abschnitt + wenige Imports) überschreiten die Schwelle.

pub mod elf;
pub mod filename;
pub mod misc;
pub mod office;
pub mod pe;
pub mod script;
pub mod strings;
pub mod util;

use crate::filetype::FileKind;
use crate::types::Category;

#[derive(Debug, Clone)]
pub struct Finding {
    /// Stabile Kennung, z. B. `pe.injection`; das erste Segment bestimmt den Detection-Namen.
    pub id: &'static str,
    pub score: i32,
    pub message: String,
    pub category: Option<Category>,
}

impl Finding {
    pub fn new(id: &'static str, score: i32, message: impl Into<String>, category: Option<Category>) -> Self {
        Finding { id, score, message: message.into(), category }
    }
}

/// Kontext einer Analyse.
#[derive(Debug, Clone)]
pub struct Context<'a> {
    /// Basisname (bei Archiv-Einträgen der Name des Eintrags).
    pub file_name: &'a str,
    /// Kleingeschriebene Endung ohne Punkt.
    pub ext: String,
    pub kind: FileKind,
    /// Tatsächliche Dateigröße.
    pub size: u64,
}

pub fn analyze(ctx: &Context, data: &[u8]) -> Vec<Finding> {
    let mut out = Vec::new();
    filename::check(ctx, &mut out);
    match ctx.kind {
        FileKind::Pe => {
            let hits = strings::scan(data);
            pe::analyze(ctx, data, &hits, &mut out);
            strings::analyze_binary(&hits, &mut out);
        }
        FileKind::Elf => {
            elf::analyze(data, &mut out);
            strings::analyze_binary(&strings::scan(data), &mut out);
        }
        FileKind::MachO => strings::analyze_binary(&strings::scan(data), &mut out),
        FileKind::Script(lang) => script::analyze(lang, data, &mut out),
        FileKind::Ole => office::analyze_ole(data, &mut out),
        FileKind::Pdf => misc::analyze_pdf(data, &mut out),
        FileKind::Lnk => misc::analyze_lnk(data, &mut out),
        _ => {}
    }
    out
}

/// `pe.injection` → `Heur.PE.Injection`
pub fn detection_name(id: &str) -> String {
    let mut parts = id.split('.');
    let first = parts.next().unwrap_or("gen");
    let platform = match first {
        "pe" => "PE",
        "elf" => "ELF",
        "ps" => "PowerShell",
        "bat" => "Batch",
        "vbs" => "VBS",
        "js" => "JS",
        "sh" => "Shell",
        "php" => "PHP",
        "py" => "Python",
        "macro" => "Macro",
        "pdf" => "PDF",
        "lnk" => "LNK",
        "file" => "File",
        "zip" => "Archive",
        "bin" => "Binary",
        other => other,
    };
    let mut name = format!("Heur.{platform}");
    for p in parts {
        name.push('.');
        for word in p.split('_') {
            let mut chars = word.chars();
            if let Some(c) = chars.next() {
                name.extend(c.to_uppercase());
                name.push_str(chars.as_str());
            }
        }
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(detection_name("pe.injection"), "Heur.PE.Injection");
        assert_eq!(detection_name("ps.download_exec"), "Heur.PowerShell.DownloadExec");
        assert_eq!(detection_name("file.rtlo"), "Heur.File.Rtlo");
    }
}
