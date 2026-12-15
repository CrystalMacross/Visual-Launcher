//! PDF- und LNK-Heuristik.

use std::sync::OnceLock;

use super::Finding;
use super::util::{self, Table, obf_table};
use crate::types::Category;

obf_table!(
    PDF_TABLE,
    [
        ("/javascript", "js"),
        ("/js", "js"),
        ("/openaction", "auto"),
        ("/launch", "launch"),
        ("/embeddedfile", "embedded"),
        ("/richmedia", "rich"),
        ("/#", "hexname"),
    ]
);

obf_table!(
    LNK_TABLE,
    [
        ("powershell", "interp"),
        ("cmd.exe", "interp"),
        ("mshta", "interp"),
        ("wscript", "interp"),
        ("cscript", "interp"),
        ("rundll32", "interp"),
        ("regsvr32", "interp"),
        ("certutil", "interp"),
        ("bitsadmin", "interp"),
        ("http://", "url"),
        ("https://", "url"),
        ("-enc ", "enc"),
        ("-encodedcommand", "enc"),
        ("-windowstyle hidden", "hidden"),
        ("-w hidden", "hidden"),
    ]
);

static PDF: OnceLock<Table> = OnceLock::new();
static LNK: OnceLock<Table> = OnceLock::new();

pub fn analyze_pdf(data: &[u8], out: &mut Vec<Finding>) {
    let h = util::cached(&PDF, PDF_TABLE, false).scan(data);
    if h.has("js") && h.has("auto") {
        out.push(Finding::new("pdf.js_autorun", 25, "PDF führt beim Öffnen automatisch JavaScript aus", Some(Category::Exploit)));
    }
    if h.has("launch") {
        out.push(Finding::new("pdf.launch", 30, "PDF kann beim Öffnen Programme starten (/Launch)", Some(Category::Exploit)));
    }
    if h.has("embedded") && (h.has("auto") || h.has("launch")) {
        out.push(Finding::new("pdf.embedded_autorun", 20, "PDF enthält eine eingebettete Datei mit automatischer Aktion", Some(Category::Dropper)));
    }
    if h.count("hexname") >= 3 {
        out.push(Finding::new("pdf.obfuscated", 15, "PDF-Objektnamen sind hexadezimal verschleiert", Some(Category::Exploit)));
    }
}

pub fn analyze_lnk(data: &[u8], out: &mut Vec<Finding>) {
    let h = util::cached(&LNK, LNK_TABLE, true).scan(data);
    if h.has("interp") {
        if h.any(&["url", "enc", "hidden"]) {
            out.push(Finding::new(
                "lnk.script_launcher",
                40,
                "Verknüpfung startet einen Interpreter mit Netzwerk-/Verschleierungsparametern",
                Some(Category::Downloader),
            ));
        } else {
            out.push(Finding::new("lnk.interpreter", 15, "Verknüpfung startet einen Skript-Interpreter", None));
        }
    }
    if data.len() > 200 * 1024 {
        out.push(Finding::new("lnk.large", 15, "Ungewöhnlich große Verknüpfung (enthält eingebettete Daten)", Some(Category::Dropper)));
    }
}
