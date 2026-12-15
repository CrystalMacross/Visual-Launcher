//! Merkmale des Dateinamens: Tarnung von Endungen.

use super::{Context, Finding};
use crate::types::Category;

const DOC_EXTS: &[&str] =
    &["pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "txt", "rtf", "jpg", "jpeg", "png", "gif", "bmp", "mp3", "mp4", "avi", "mov", "csv", "odt"];
const EXEC_EXTS: &[&str] = &["exe", "scr", "com", "bat", "cmd", "js", "jse", "vbs", "vbe", "ps1", "lnk", "jar", "hta", "msi", "pif", "cpl", "wsf"];

pub fn check(ctx: &Context, out: &mut Vec<Finding>) {
    let name = ctx.file_name;

    // Unicode-Steuerzeichen, die die Leserichtung umkehren („gpj.exe“ wird als „exe.jpg“ angezeigt).
    if name.chars().any(|c| matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')) {
        out.push(Finding::new("file.rtlo", 50, "Dateiname enthält Unicode-Umkehrzeichen (täuscht eine harmlose Endung vor)", Some(Category::Trojan)));
    }

    let trimmed = name.trim_end_matches([' ', '.']);
    if let Some((stem, last)) = trimmed.rsplit_once('.') {
        let last = last.trim().to_ascii_lowercase();
        if EXEC_EXTS.contains(&last.as_str()) {
            if let Some((_, prev)) = stem.rsplit_once('.')
                && DOC_EXTS.contains(&prev.trim().to_ascii_lowercase().as_str())
            {
                out.push(Finding::new(
                    "file.double_extension",
                    45,
                    format!("Doppelte Endung („.{}.{}“) tarnt ein Programm als Dokument", prev.trim(), last),
                    Some(Category::Trojan),
                ));
            }
            if name.contains("        ") {
                out.push(Finding::new(
                    "file.padded_name",
                    30,
                    "Dateiname ist mit vielen Leerzeichen aufgefüllt, um die echte Endung zu verbergen",
                    Some(Category::Trojan),
                ));
            }
        }
    }

    if ctx.kind.is_native_executable() && DOC_EXTS.contains(&ctx.ext.as_str()) {
        out.push(Finding::new(
            "file.disguised",
            50,
            format!("Die Datei heißt „.{}“, ist aber in Wahrheit ein ausführbares Programm", ctx.ext),
            Some(Category::Trojan),
        ));
    }

    if matches!(ctx.kind, crate::filetype::FileKind::Pe) && matches!(ctx.ext.as_str(), "scr" | "pif" | "com") {
        out.push(Finding::new("file.exotic_ext", 10, format!("Programm mit unüblicher Endung „.{}“", ctx.ext), None));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filetype::FileKind;

    fn run(name: &str, kind: FileKind) -> Vec<&'static str> {
        let ctx = Context { file_name: name, ext: crate::filetype::extension(name), kind, size: 1000 };
        let mut out = Vec::new();
        check(&ctx, &mut out);
        out.iter().map(|f| f.id).collect()
    }

    #[test]
    fn detects_disguises() {
        assert_eq!(run("rechnung.pdf.exe", FileKind::Pe), vec!["file.double_extension"]);
        assert!(run("foto\u{202E}gpj.exe", FileKind::Pe).contains(&"file.rtlo"));
        assert!(run("bild.jpg", FileKind::Pe).contains(&"file.disguised"));
        assert!(run("lebenslauf.pdf          .exe", FileKind::Pe).contains(&"file.padded_name"));
        assert!(run("notizen.txt", FileKind::Text).is_empty());
        assert!(run("setup.exe", FileKind::Pe).is_empty());
        assert!(run("archiv.tar.gz", FileKind::Gzip).is_empty());
    }
}
