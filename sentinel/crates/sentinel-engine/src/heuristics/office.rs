//! Makro-Analyse für Office-Dokumente (OLE2-Container und `vbaProject.bin` in OOXML).
//!
//! Die VBA-Quelltexte liegen im OLE-Container komprimiert (MS-OVBA). Wir entpacken sie und
//! suchen dann nach Auto-Start-Prozeduren und verdächtigen Aufrufen.

use std::io::{Cursor, Read};
use std::sync::OnceLock;

use super::Finding;
use super::util::{self, Table, obf_table};
use crate::types::Category;

obf_table!(
    MACRO_TABLE,
    [
        ("autoopen", "auto"),
        ("auto_open", "auto"),
        ("autoexec", "auto"),
        ("document_open", "auto"),
        ("workbook_open", "auto"),
        ("document_new", "auto"),
        ("shell(", "shell"),
        ("shell \"", "shell"),
        ("wscript.shell", "shell"),
        ("shellexecute", "shell"),
        ("application.run", "shell"),
        ("powershell", "ps"),
        ("cmd /c", "cmd"),
        ("cmd.exe", "cmd"),
        ("urldownloadtofile", "urldl"),
        ("msxml2.xmlhttp", "xhr"),
        ("microsoft.xmlhttp", "xhr"),
        ("winhttp.winhttprequest", "xhr"),
        ("adodb.stream", "adodb"),
        ("savetofile", "savetofile"),
        ("chr(", "chr"),
        ("chrw(", "chr"),
        ("virtualalloc", "valloc"),
        ("rtlmovememory", "valloc"),
        ("createthread", "createthread"),
        ("winmgmts", "wmi"),
        ("vbhide", "hidden"),
        ("-windowstyle hidden", "hidden"),
        ("-encodedcommand", "enc"),
        ("-enc ", "enc"),
    ]
);

static TABLE: OnceLock<Table> = OnceLock::new();

/// Entpackt einen MS-OVBA-Container (`0x01` + Chunks).
pub fn ovba_decompress(data: &[u8]) -> Option<Vec<u8>> {
    const MAX_OUT: usize = 16 * 1024 * 1024;
    if data.first() != Some(&1) {
        return None;
    }
    let mut out: Vec<u8> = Vec::new();
    let mut pos = 1usize;
    while pos + 2 <= data.len() {
        let header = u16::from_le_bytes([data[pos], data[pos + 1]]);
        if (header >> 12) & 0x7 != 0b011 {
            return if out.is_empty() { None } else { Some(out) };
        }
        let chunk_end = (pos + (header & 0x0FFF) as usize + 3).min(data.len());
        let compressed = header & 0x8000 != 0;
        let mut p = pos + 2;
        if !compressed {
            let end = (p + 4096).min(data.len());
            out.extend_from_slice(&data[p..end]);
            pos = end;
            continue;
        }
        let chunk_out_start = out.len();
        while p < chunk_end {
            let flags = data[p];
            p += 1;
            for bit in 0..8 {
                if p >= chunk_end {
                    break;
                }
                if flags & (1 << bit) == 0 {
                    out.push(data[p]);
                    p += 1;
                } else {
                    if p + 2 > chunk_end {
                        return Some(out);
                    }
                    let token = u16::from_le_bytes([data[p], data[p + 1]]);
                    p += 2;
                    let diff = out.len() - chunk_out_start;
                    let mut bit_count = 4u32;
                    while (1usize << bit_count) < diff {
                        bit_count += 1;
                    }
                    let length_mask = 0xFFFFu16 >> bit_count;
                    let length = (token & length_mask) as usize + 3;
                    let offset = ((token & !length_mask) >> (16 - bit_count)) as usize + 1;
                    if offset > diff {
                        return None;
                    }
                    for _ in 0..length {
                        let b = out[out.len() - offset];
                        out.push(b);
                    }
                }
            }
            if out.len() > MAX_OUT {
                return Some(out);
            }
        }
        pos = chunk_end;
    }
    Some(out)
}

/// Ergebnis der Makro-Extraktion.
#[derive(Debug, Default)]
pub struct Macros {
    /// Der Container enthält ein VBA-Projekt.
    pub present: bool,
    /// Entpackter VBA-Quelltext aller Module.
    pub code: Vec<u8>,
}

pub fn extract_macros(data: &[u8]) -> Macros {
    let mut result = Macros::default();
    let Ok(mut cf) = cfb::CompoundFile::open(Cursor::new(data)) else { return result };
    let streams: Vec<std::path::PathBuf> = cf.walk().filter(|e| e.is_stream()).map(|e| e.path().to_path_buf()).collect();
    for path in streams {
        let comps: Vec<String> = path.components().map(|c| c.as_os_str().to_string_lossy().to_ascii_uppercase()).collect();
        let in_vba = comps.len() >= 2 && comps[comps.len() - 2] == "VBA";
        if !in_vba {
            continue;
        }
        result.present = true;
        let name = comps.last().map(String::as_str).unwrap_or("");
        if name == "DIR" || name == "_VBA_PROJECT" || name.starts_with("__SRP_") {
            continue;
        }
        let mut raw = Vec::new();
        if let Ok(mut s) = cf.open_stream(&path)
            && s.by_ref().take(8 * 1024 * 1024).read_to_end(&mut raw).is_err()
        {
            continue;
        }
        // Der komprimierte Quelltext beginnt hinter dem „Performance Cache“ – Kandidaten ausprobieren.
        let mut attempts = 0;
        for i in 0..raw.len().saturating_sub(3) {
            if raw[i] != 1 || (u16::from_le_bytes([raw[i + 1], raw[i + 2]]) >> 12) & 0x7 != 0b011 {
                continue;
            }
            attempts += 1;
            if attempts > 200 {
                break;
            }
            if let Some(text) = ovba_decompress(&raw[i..])
                && text.starts_with(b"Attribute ")
            {
                result.code.extend_from_slice(&text);
                result.code.push(b'\n');
                break;
            }
        }
    }
    result
}

pub fn analyze_ole(data: &[u8], out: &mut Vec<Finding>) {
    analyze_macros(&extract_macros(data), out);
}

pub fn analyze_macros(m: &Macros, out: &mut Vec<Finding>) {
    if !m.present {
        return;
    }
    out.push(Finding::new("macro.present", 8, "Enthält VBA-Makros", Some(Category::Macro)));
    if m.code.is_empty() {
        return;
    }
    let h = util::cached(&TABLE, MACRO_TABLE, false).scan(&m.code);
    let launches = h.any(&["shell", "ps", "cmd"]);
    if h.has("auto") {
        out.push(Finding::new("macro.autoexec", 10, "Makro startet automatisch beim Öffnen", Some(Category::Macro)));
        if launches {
            out.push(Finding::new("macro.auto_shell", 30, "Makro startet beim Öffnen automatisch Programme oder Befehle", Some(Category::Macro)));
        }
    }
    if h.has("urldl") || (h.has("xhr") && h.has("adodb") && h.has("savetofile")) {
        out.push(Finding::new("macro.downloader", 30, "Makro lädt Dateien aus dem Internet herunter", Some(Category::Macro)));
    }
    if h.has("valloc") && (h.has("createthread") || h.count("valloc") >= 2) {
        out.push(Finding::new("macro.shellcode", 45, "Makro lädt Maschinencode in den Speicher (Shellcode)", Some(Category::Macro)));
    }
    if util::dense(h.count("chr"), m.code.len(), 40, 2.0) {
        out.push(Finding::new(
            "macro.obfuscated",
            15,
            "Makro baut Text massenhaft aus Zeichencodes zusammen (Verschleierung)",
            Some(Category::Macro),
        ));
    }
    if h.has("wmi") && h.has("ps") {
        out.push(Finding::new("macro.wmi_powershell", 15, "Makro startet PowerShell über WMI", Some(Category::Macro)));
    }
    if (h.has("hidden") && launches) || h.has("enc") {
        out.push(Finding::new("macro.stealth", 20, "Makro startet Programme versteckt oder verschlüsselt", Some(Category::Macro)));
    }
}

#[cfg(test)]
pub(crate) mod testutil {
    use std::io::{Cursor, Write};

    /// Erzeugt einen gültigen MS-OVBA-Container nur aus Literalen (ohne Kopier-Tokens).
    pub fn ovba_compress_literal(text: &[u8]) -> Vec<u8> {
        let mut out = vec![1u8];
        for chunk in text.chunks(3640) {
            let mut body = Vec::new();
            for group in chunk.chunks(8) {
                body.push(0u8);
                body.extend_from_slice(group);
            }
            let header = (((body.len() + 2 - 3) as u16) & 0x0FFF) | 0x3000 | 0x8000;
            out.extend_from_slice(&header.to_le_bytes());
            out.extend_from_slice(&body);
        }
        out
    }

    /// Baut ein minimales OLE-Dokument mit VBA-Modul.
    pub fn ole_with_macro(source: &str) -> Vec<u8> {
        let mut cf = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
        cf.create_storage("/Macros").unwrap();
        cf.create_storage("/Macros/VBA").unwrap();
        let module = format!("Attribute VB_Name = \"Module1\"\r\n{source}");
        let mut stream = cf.create_stream("/Macros/VBA/Module1").unwrap();
        stream.write_all(&ovba_compress_literal(module.as_bytes())).unwrap();
        drop(stream);
        cf.create_stream("/Macros/VBA/_VBA_PROJECT").unwrap().write_all(&[0xCC, 0x61, 0xFF, 0xFF, 0, 0, 0]).unwrap();
        cf.into_inner().into_inner()
    }
}

#[cfg(test)]
mod tests {
    use super::testutil::*;
    use super::*;
    use crate::heuristics::util::obf_str;

    #[test]
    fn ovba_roundtrip_literal() {
        let text = b"Attribute VB_Name = \"X\"\r\nSub AutoOpen()\r\nEnd Sub\r\n".repeat(200);
        assert_eq!(ovba_decompress(&ovba_compress_literal(&text)).unwrap(), text);
    }

    #[test]
    fn ovba_copy_tokens() {
        // Von einem unabhängigen Dekoder (oletools) bestätigter Vektor mit Kopier-Tokens.
        let compressed: Vec<u8> = vec![
            0x01, 0x2F, 0xB0, 0x00, 0x23, 0x61, 0x61, 0x61, 0x62, 0x63, 0x64, 0x65, 0x82, 0x66, 0x00, 0x70, 0x61, 0x67, 0x68, 0x69, 0x6A, 0x01, 0x38,
            0x08, 0x61, 0x6B, 0x6C, 0x00, 0x20, 0x6D, 0x6E, 0x6F, 0x70, 0x06, 0x71, 0x02, 0x70, 0x04, 0x00, 0x72, 0x73, 0x74, 0x75, 0x76, 0x10, 0x77,
            0x78, 0x79, 0x7A, 0x00, 0x2C,
        ];
        assert_eq!(ovba_decompress(&compressed).unwrap(), b"#aaabcdefaaaaghijaaaaaklaaamnopqaaaaaaaaaaaarstuvwxyzaaa");
    }

    #[test]
    fn ovba_multi_chunk_with_copy_tokens() {
        let expected = b"Attribute VB_Name = \"Module1\"\r\nSub AutoOpen()\r\n  Shell \"cmd /c calc\"\r\nEnd Sub\r\n".repeat(150);
        let out = ovba_decompress(include_bytes!("testdata/ovba_big.bin")).unwrap();
        assert_eq!(out.len(), expected.len());
        assert_eq!(out, expected);
    }

    #[test]
    fn macro_document_scoring() {
        let doc = ole_with_macro(&obf_str!(
            "Sub AutoOpen()\r\n  Dim s As String\r\n  s = \"powershell -w hidden -enc AAAA\"\r\n  Shell s, vbHide\r\nEnd Sub\r\n"
        ));
        let mut out = Vec::new();
        analyze_ole(&doc, &mut out);
        let ids: Vec<_> = out.iter().map(|f| f.id).collect();
        assert!(ids.contains(&"macro.auto_shell"), "{ids:?}");
        assert!(ids.contains(&"macro.stealth"), "{ids:?}");
        assert!(out.iter().map(|f| f.score).sum::<i32>() >= 60);
    }

    #[test]
    fn harmless_macro_is_low() {
        let doc = ole_with_macro("Sub Hallo()\r\n  MsgBox \"Hallo\"\r\nEnd Sub\r\n");
        let mut out = Vec::new();
        analyze_ole(&doc, &mut out);
        assert!(out.iter().map(|f| f.score).sum::<i32>() <= 8);
    }

    #[test]
    fn garbage_is_ignored() {
        let mut out = Vec::new();
        analyze_ole(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1, 1, 2, 3], &mut out);
        assert!(out.is_empty());
    }
}
