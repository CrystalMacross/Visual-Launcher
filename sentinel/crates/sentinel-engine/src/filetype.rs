//! Dateityp-Erkennung anhand von Magic Bytes, Endung und Inhalt.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScriptLang {
    PowerShell,
    Batch,
    VbScript,
    JScript,
    Hta,
    Wsf,
    Shell,
    Python,
    Php,
    Perl,
    /// ASP/ASPX/JSP u. ä.
    WebScript,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileKind {
    Pe,
    Elf,
    MachO,
    JavaClass,
    /// OLE2/Compound File (klassische Office-Dokumente)
    Ole,
    Zip,
    Pdf,
    Lnk,
    Rar,
    SevenZip,
    Gzip,
    Image,
    Html,
    Script(ScriptLang),
    Text,
    Binary,
}

impl FileKind {
    /// Klassenname für das Feld `file_types` in Regeldateien.
    pub fn class(self) -> &'static str {
        match self {
            FileKind::Pe => "pe",
            FileKind::Elf => "elf",
            FileKind::MachO => "macho",
            FileKind::JavaClass => "java",
            FileKind::Ole => "office",
            FileKind::Zip | FileKind::Rar | FileKind::SevenZip | FileKind::Gzip => "archive",
            FileKind::Pdf => "pdf",
            FileKind::Lnk => "lnk",
            FileKind::Image => "image",
            FileKind::Html => "html",
            FileKind::Script(_) => "script",
            FileKind::Text => "text",
            FileKind::Binary => "binary",
        }
    }

    pub fn is_native_executable(self) -> bool {
        matches!(self, FileKind::Pe | FileKind::Elf | FileKind::MachO)
    }
}

/// Kleingeschriebene Endung ohne Punkt; Leerzeichen/Punkte am Ende werden ignoriert
/// (Windows ignoriert sie ebenfalls).
pub fn extension(file_name: &str) -> String {
    let name = file_name.trim_end_matches([' ', '.']);
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() || !ext.is_empty() => ext.trim().to_ascii_lowercase(),
        _ => String::new(),
    }
}

/// Letzte Komponente eines Pfades (auch für Archiv-Einträge mit `/`).
pub fn base_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

pub fn script_lang_for_extension(ext: &str) -> Option<ScriptLang> {
    Some(match ext {
        "ps1" | "psm1" | "psd1" | "ps1xml" => ScriptLang::PowerShell,
        "bat" | "cmd" | "btm" => ScriptLang::Batch,
        "vbs" | "vbe" | "vba" => ScriptLang::VbScript,
        "js" | "jse" | "mjs" => ScriptLang::JScript,
        "hta" => ScriptLang::Hta,
        "wsf" | "wsh" => ScriptLang::Wsf,
        "sh" | "bash" | "zsh" | "ksh" | "command" => ScriptLang::Shell,
        "py" | "pyw" => ScriptLang::Python,
        "php" | "php3" | "php4" | "php5" | "php7" | "phtml" | "phar" => ScriptLang::Php,
        "pl" | "pm" => ScriptLang::Perl,
        "asp" | "aspx" | "ashx" | "asmx" | "jsp" | "jspx" => ScriptLang::WebScript,
        _ => return None,
    })
}

fn is_pe(data: &[u8]) -> bool {
    if data.len() < 0x40 || &data[..2] != b"MZ" {
        return false;
    }
    let e_lfanew = u32::from_le_bytes([data[0x3c], data[0x3d], data[0x3e], data[0x3f]]) as usize;
    e_lfanew.checked_add(4).is_some_and(|end| end <= data.len() && &data[e_lfanew..end] == b"PE\0\0")
}

/// Hat die Datei einen Unicode-BOM, oder sieht sie wie Text aus (keine NUL-/Steuerzeichen)?
pub fn looks_like_text(data: &[u8]) -> bool {
    let sample = &data[..data.len().min(8192)];
    if sample.starts_with(&[0xFF, 0xFE]) || sample.starts_with(&[0xFE, 0xFF]) || sample.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return true;
    }
    let mut control = 0usize;
    for &b in sample {
        if b == 0 {
            return false;
        }
        if b < 0x20 && !matches!(b, b'\t' | b'\n' | b'\r' | 0x0c | 0x1b) {
            control += 1;
        }
    }
    control * 100 <= sample.len().max(1)
}

fn shebang_lang(data: &[u8]) -> Option<ScriptLang> {
    if !data.starts_with(b"#!") {
        return None;
    }
    let line_end = data.iter().position(|&b| b == b'\n').unwrap_or(data.len().min(128));
    let line = String::from_utf8_lossy(&data[2..line_end.min(data.len())]).to_ascii_lowercase();
    let word = |w: &str| line.split(|c: char| !c.is_ascii_alphanumeric()).any(|t| t == w);
    if word("sh") || word("bash") || word("zsh") || word("dash") || word("ksh") {
        Some(ScriptLang::Shell)
    } else if line.contains("python") {
        Some(ScriptLang::Python)
    } else if word("perl") {
        Some(ScriptLang::Perl)
    } else if word("php") {
        Some(ScriptLang::Php)
    } else {
        None
    }
}

pub fn detect(file_name: &str, data: &[u8]) -> FileKind {
    let ext = extension(file_name);

    if is_pe(data) {
        return FileKind::Pe;
    }
    if data.starts_with(b"\x7fELF") {
        return FileKind::Elf;
    }
    if data.len() >= 8 {
        match &data[..4] {
            [0xFE, 0xED, 0xFA, 0xCE] | [0xFE, 0xED, 0xFA, 0xCF] | [0xCE, 0xFA, 0xED, 0xFE] | [0xCF, 0xFA, 0xED, 0xFE] => {
                return FileKind::MachO;
            }
            [0xCA, 0xFE, 0xBA, 0xBE] => {
                let n = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
                return if n < 45 { FileKind::MachO } else { FileKind::JavaClass };
            }
            _ => {}
        }
    }
    if data.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) {
        return FileKind::Ole;
    }
    if data.starts_with(b"PK\x03\x04") || data.starts_with(b"PK\x05\x06") || data.starts_with(b"PK\x07\x08") {
        return FileKind::Zip;
    }
    if data[..data.len().min(1024)].windows(5).any(|w| w == b"%PDF-") {
        return FileKind::Pdf;
    }
    if data.len() >= 20 && data[..4] == [0x4C, 0, 0, 0] && data[4..20] == [0x01, 0x14, 0x02, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46] {
        return FileKind::Lnk;
    }
    if data.starts_with(b"Rar!\x1a\x07") {
        return FileKind::Rar;
    }
    if data.starts_with(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]) {
        return FileKind::SevenZip;
    }
    if data.starts_with(&[0x1F, 0x8B]) {
        return FileKind::Gzip;
    }
    if data.starts_with(&[0x89, b'P', b'N', b'G'])
        || data.starts_with(&[0xFF, 0xD8, 0xFF])
        || data.starts_with(b"GIF8")
        || (data.len() > 12 && &data[..4] == b"RIFF" && &data[8..12] == b"WEBP")
    {
        return FileKind::Image;
    }

    if let Some(lang) = script_lang_for_extension(&ext) {
        return FileKind::Script(lang);
    }
    if !looks_like_text(data) {
        return FileKind::Binary;
    }
    if let Some(lang) = shebang_lang(data) {
        return FileKind::Script(lang);
    }
    if matches!(ext.as_str(), "html" | "htm" | "xhtml" | "svg") {
        return FileKind::Html;
    }
    let head = String::from_utf8_lossy(&data[..data.len().min(512)]).to_ascii_lowercase();
    if head.contains("<!doctype html") || head.contains("<html") {
        return FileKind::Html;
    }
    FileKind::Text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions() {
        assert_eq!(extension("Foo.EXE"), "exe");
        assert_eq!(extension("a.tar.gz"), "gz");
        assert_eq!(extension("noext"), "");
        assert_eq!(extension("rechnung.pdf   .exe"), "exe");
        assert_eq!(extension("x.exe . "), "exe");
        assert_eq!(base_name("dir/sub\\file.txt"), "file.txt");
    }

    #[test]
    fn magic() {
        assert_eq!(detect("a.bin", b"\x7fELF\x02\x01\x01"), FileKind::Elf);
        assert_eq!(detect("a.zip", b"PK\x03\x04rest"), FileKind::Zip);
        assert_eq!(detect("a.pdf", b"%PDF-1.7\n"), FileKind::Pdf);
        assert_eq!(detect("a.txt", b"hallo welt\n"), FileKind::Text);
        assert_eq!(detect("a.dat", &[0, 1, 2, 3, 0, 0]), FileKind::Binary);
        assert_eq!(detect("run", b"#!/bin/bash\necho hi\n"), FileKind::Script(ScriptLang::Shell));
        assert_eq!(detect("x.ps1", b"Write-Host hi"), FileKind::Script(ScriptLang::PowerShell));
        assert_eq!(detect("i.html", b"<html></html>"), FileKind::Html);
    }
}
