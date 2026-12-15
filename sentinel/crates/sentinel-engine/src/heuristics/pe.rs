//! Heuristik für Windows-Programme (PE/COFF).

use goblin::pe::PE;
use goblin::pe::section_table::{IMAGE_SCN_CNT_CODE, IMAGE_SCN_MEM_EXECUTE, IMAGE_SCN_MEM_WRITE};

use super::strings::distinct;
use super::util::{self, Hits};
use super::{Context, Finding};
use crate::types::Category;

/// `(Abschnittsname, Packer, Punkte)`
const PACKERS: &[(&str, &str, i32)] = &[
    ("upx0", "UPX", 20),
    ("upx1", "UPX", 20),
    ("upx2", "UPX", 20),
    ("upx!", "UPX", 20),
    (".aspack", "ASPack", 20),
    (".adata", "ASPack", 20),
    (".themida", "Themida", 30),
    (".winlice", "WinLicense", 30),
    (".vmp0", "VMProtect", 30),
    (".vmp1", "VMProtect", 30),
    (".vmp2", "VMProtect", 30),
    (".enigma1", "Enigma Protector", 25),
    (".enigma2", "Enigma Protector", 25),
    (".petite", "Petite", 20),
    (".nsp0", "NsPack", 25),
    (".nsp1", "NsPack", 25),
    (".nsp2", "NsPack", 25),
    (".mpress1", "MPRESS", 20),
    (".mpress2", "MPRESS", 20),
    (".packed", "unbekannter Packer", 20),
    (".perplex", "Perplex", 25),
    ("pec1", "PECompact", 20),
    ("pec2", "PECompact", 20),
    (".y0da", "Y0da Protector", 25),
];

struct Sec {
    name: String,
    exec: bool,
    write: bool,
    vsize: u32,
    raw: u32,
    entropy: f64,
}

fn has_prefix(names: &[String], api: &str) -> bool {
    names.iter().any(|n| n.starts_with(api))
}
fn has_exact(names: &[String], api: &str) -> bool {
    names.iter().any(|n| n == api)
}
fn any_prefix(names: &[String], apis: &[&str]) -> bool {
    apis.iter().any(|a| has_prefix(names, a))
}

pub fn analyze(ctx: &Context, data: &[u8], hits: &Hits, out: &mut Vec<Finding>) {
    let pe = match PE::parse(data) {
        Ok(pe) => pe,
        Err(_) => {
            out.push(Finding::new("pe.malformed", 10, "PE-Header ist unvollständig, beschädigt oder ungewöhnlich aufgebaut", None));
            return;
        }
    };

    let optional = pe.header.optional_header.as_ref();
    let is_dll = pe.is_lib;
    let is_dotnet = pe.clr_data.is_some();
    let signed = !pe.certificates.is_empty() || optional.and_then(|o| o.data_directories.get_certificate_table()).is_some_and(|d| d.size > 0);
    let subsystem = optional.map(|o| o.windows_fields.subsystem).unwrap_or(0);

    // ---- Abschnitte -------------------------------------------------------------------------
    let mut secs: Vec<Sec> = Vec::new();
    let mut max_raw_end = 0usize;
    for s in &pe.sections {
        let ptr = s.pointer_to_raw_data as usize;
        let size = s.size_of_raw_data as usize;
        let end = ptr.saturating_add(size);
        if size > 0 {
            max_raw_end = max_raw_end.max(end.min(data.len()));
        }
        let raw = if ptr < data.len() { &data[ptr..end.min(data.len())] } else { &[][..] };
        secs.push(Sec {
            name: s.name().unwrap_or("?").to_string(),
            exec: s.characteristics & (IMAGE_SCN_MEM_EXECUTE | IMAGE_SCN_CNT_CODE) != 0,
            write: s.characteristics & IMAGE_SCN_MEM_WRITE != 0,
            vsize: s.virtual_size,
            raw: s.size_of_raw_data,
            entropy: if raw.len() >= 2048 { util::entropy(raw) } else { 0.0 },
        });
    }

    // Packer anhand der Abschnittsnamen
    let mut packer_found = false;
    for s in &secs {
        let lname = s.name.to_ascii_lowercase();
        if let Some((_, packer, score)) = PACKERS.iter().find(|(n, _, _)| *n == lname) {
            out.push(Finding::new(
                "pe.packer",
                *score,
                format!("Mit {packer} gepackt oder geschützt (Abschnitt „{}“)", s.name),
                Some(Category::Packed),
            ));
            packer_found = true;
            break;
        }
    }

    // Abschnitt gleichzeitig beschreibbar und ausführbar
    let wx: Vec<&str> = secs.iter().filter(|s| s.exec && s.write).map(|s| s.name.as_str()).collect();
    if !wx.is_empty() {
        out.push(Finding::new("pe.section_wx", 15, format!("Abschnitt {} ist gleichzeitig beschreibbar und ausführbar", wx.join(", ")), None));
    }

    // Hohe Entropie in Code-Abschnitten = verschlüsselter/komprimierter Code
    let hot_code: Vec<&Sec> = secs.iter().filter(|s| s.exec && s.raw >= 4096 && s.entropy >= 7.2).collect();
    if !hot_code.is_empty() {
        out.push(Finding::new(
            "pe.packed_code",
            25,
            format!("Code-Abschnitt „{}“ ist verschlüsselt oder komprimiert (Entropie {:.2})", hot_code[0].name, hot_code[0].entropy),
            Some(Category::Packed),
        ));
    } else if let Some(s) = secs.iter().find(|s| !s.exec && s.raw >= 32768 && s.entropy >= 7.6 && !matches!(s.name.as_str(), ".rsrc" | ".reloc")) {
        out.push(Finding::new(
            "pe.packed_data",
            8,
            format!("Daten-Abschnitt „{}“ ist hochgradig komprimiert/verschlüsselt (Entropie {:.2})", s.name, s.entropy),
            None,
        ));
    }

    // Entpack-Platz: ausführbarer Abschnitt ohne Rohdaten, aber großer virtueller Größe
    if !packer_found && let Some(s) = secs.iter().find(|s| s.exec && s.raw == 0 && s.vsize >= 65536) {
        out.push(Finding::new(
            "pe.unpack_space",
            15,
            format!("Abschnitt „{}“ ist leer, reserviert aber viel Speicher (typisch für Entpacker)", s.name),
            Some(Category::Packed),
        ));
    }

    // ---- Einstiegspunkt ---------------------------------------------------------------------
    if !is_dll && !is_dotnet {
        let entry = pe.entry;
        if entry == 0 {
            out.push(Finding::new("pe.entry_none", 10, "Programm ohne Einstiegspunkt", None));
        } else {
            let containing = pe.sections.iter().position(|s| {
                let span = s.virtual_size.max(s.size_of_raw_data);
                entry >= s.virtual_address && entry < s.virtual_address.saturating_add(span)
            });
            match containing {
                None => out.push(Finding::new("pe.entry_outside", 25, "Einstiegspunkt liegt außerhalb aller Abschnitte", None)),
                Some(i) => {
                    if !secs[i].exec {
                        out.push(Finding::new(
                            "pe.entry_non_exec",
                            20,
                            format!("Einstiegspunkt liegt im nicht ausführbaren Abschnitt „{}“", secs[i].name),
                            None,
                        ));
                    } else if secs.len() >= 3 && i == secs.len() - 1 {
                        out.push(Finding::new(
                            "pe.entry_last_section",
                            10,
                            format!("Einstiegspunkt liegt im letzten Abschnitt „{}“", secs[i].name),
                            None,
                        ));
                    }
                }
            }
        }
    }

    // ---- Imports ----------------------------------------------------------------------------
    let names: Vec<String> = pe.imports.iter().map(|i| i.name.to_ascii_lowercase()).collect();
    if !is_dotnet && !is_dll && data.len() > 16 * 1024 {
        if names.is_empty() {
            out.push(Finding::new("pe.no_imports", 20, "Importiert keine Funktionen – löst Windows-APIs erst zur Laufzeit auf", None));
        } else if names.len() < 6 {
            out.push(Finding::new(
                "pe.few_imports",
                12,
                format!("Importiert nur {} Funktionen (löst APIs vermutlich zur Laufzeit auf)", names.len()),
                None,
            ));
        } else if names.len() < 20 && has_prefix(&names, "loadlibrary") && has_exact(&names, "getprocaddress") {
            out.push(Finding::new("pe.dynamic_imports", 8, "Löst viele Windows-APIs dynamisch über GetProcAddress auf", None));
        }
    }

    // Bibliotheken (DLLs) importieren Prozess-/Netzwerk-APIs oft legitim – kernel32/kernelbase/wow64/msi setzen sie
    // sogar selbst um. Solche API-Kombinationen zählen in einer DLL deshalb nur etwa 40 %.
    let api_score = |score: i32| if is_dll { (score * 2 + 2) / 5 } else { score };
    let api_note = if is_dll { " – in einer DLL nur schwach gewertet" } else { "" };

    let alloc = any_prefix(&names, &["virtualallocex", "ntallocatevirtualmemory", "zwallocatevirtualmemory"]);
    let write = any_prefix(&names, &["writeprocessmemory", "ntwritevirtualmemory", "zwwritevirtualmemory"]);
    let remote_exec = any_prefix(
        &names,
        &["createremotethread", "ntcreatethreadex", "queueuserapc", "setthreadcontext", "rtlcreateuserthread", "ntqueueapcthread"],
    );
    if write && remote_exec && alloc {
        let hollowing = any_prefix(&names, &["ntunmapviewofsection", "zwunmapviewofsection"]);
        if hollowing {
            out.push(Finding::new(
                "pe.hollowing",
                api_score(45),
                format!("Kann fremde Prozesse aushöhlen (Process Hollowing: NtUnmapViewOfSection + WriteProcessMemory + SetThreadContext){api_note}"),
                Some(Category::Trojan),
            ));
        } else {
            out.push(Finding::new(
                "pe.injection",
                api_score(35),
                format!("Kann Code in fremde Prozesse einschleusen (VirtualAllocEx + WriteProcessMemory + CreateRemoteThread){api_note}"),
                Some(Category::Trojan),
            ));
        }
    }

    let hook = has_prefix(&names, "setwindowshookex");
    let keystate = any_prefix(&names, &["getasynckeystate", "getkeyboardstate", "getkeystate"]);
    if hook && keystate {
        let net = any_prefix(&names, &["internetopen", "internetconnect", "httpsendrequest", "winhttp", "wsasend", "wsasocket"])
            || has_exact(&names, "send");
        out.push(Finding::new(
            "pe.keylogger",
            api_score(if net { 40 } else { 20 }),
            format!(
                "{}{api_note}",
                if net {
                    "Überwacht Tastatureingaben und besitzt Netzwerkfunktionen (Keylogger-Muster)"
                } else {
                    "Überwacht Tastatureingaben über Hooks (Keylogger-Muster)"
                }
            ),
            Some(Category::Trojan),
        ));
    }

    let downloads = any_prefix(&names, &["urldownloadtofile", "urldownloadtocachefile"])
        || (has_prefix(&names, "internetreadfile") && has_prefix(&names, "internetopenurl"));
    let launches = any_prefix(&names, &["shellexecute", "winexec", "createprocess"]);
    if downloads && launches {
        out.push(Finding::new(
            "pe.downloader",
            api_score(25),
            format!("Lädt Dateien aus dem Internet und startet sie (URLDownloadToFile + ShellExecute/CreateProcess){api_note}"),
            Some(Category::Downloader),
        ));
    }

    let antidebug = ["isdebuggerpresent", "checkremotedebuggerpresent", "ntqueryinformationprocess", "outputdebugstring", "ntsetinformationthread"]
        .iter()
        .filter(|a| has_prefix(&names, a))
        .count();
    if antidebug >= 3 {
        out.push(Finding::new("pe.anti_debug", 8, "Enthält mehrere Anti-Debugging-Funktionen", None));
    }

    if hits.has("priv:debug") && has_prefix(&names, "adjusttokenprivileges") {
        out.push(Finding::new("pe.debug_privilege", 10, "Fordert das Debug-Privileg (SeDebugPrivilege) an", None));
    }
    if distinct(hits, "persist:") > 0 && has_prefix(&names, "regsetvalue") {
        out.push(Finding::new("pe.autostart", 10, "Schreibt Autostart-Einträge in die Registry", None));
    }

    // ---- Struktur: Overlay, eingebettete Programme, Treiber ----------------------------------
    if max_raw_end > 0 && data.len() > max_raw_end {
        let cert = optional.and_then(|o| o.data_directories.get_certificate_table()).map(|d| d.size as usize).unwrap_or(0);
        let overlay_len = data.len() - max_raw_end;
        let overlay_len = overlay_len.saturating_sub(cert);
        let is_installer = distinct(hits, "installer:") > 0;
        if overlay_len > 128 * 1024 && !is_installer {
            let sample = &data[max_raw_end..(max_raw_end + overlay_len).min(max_raw_end + (1 << 20)).min(data.len())];
            if util::entropy(sample) >= 7.6 {
                out.push(Finding::new(
                    "pe.encrypted_overlay",
                    10,
                    format!("Hängt {} KiB verschlüsselte Daten an das Programm an", overlay_len / 1024),
                    Some(Category::Dropper),
                ));
            }
        }
    }
    if hits.count("dosstub:1") >= 2 && !is_dotnet {
        out.push(Finding::new("pe.embedded_exe", 10, "Enthält eingebettete ausführbare Dateien", Some(Category::Dropper)));
    }
    if subsystem == 1 && !signed {
        out.push(Finding::new("pe.driver_unsigned", 15, "Unsignierter Kerneltreiber", None));
    }

    if signed {
        out.push(Finding::new("pe.signed", -12, "Besitzt eine digitale Signatur (Gültigkeit wird im Prototyp nicht geprüft)", None));
    }
    let _ = ctx;
}

#[cfg(test)]
pub(crate) mod testutil {
    //! Baut minimale, gültige PE32+-Dateien für Tests (keine echten Programme im Repository nötig).

    pub const CODE: u32 = 0x0000_0020;
    pub const INIT_DATA: u32 = 0x0000_0040;
    pub const MEM_EXEC: u32 = 0x2000_0000;
    pub const MEM_READ: u32 = 0x4000_0000;
    pub const MEM_WRITE: u32 = 0x8000_0000;

    pub struct Sec {
        pub name: &'static str,
        pub data: Vec<u8>,
        /// 0 = Größe der Rohdaten
        pub vsize: u32,
        pub flags: u32,
    }

    pub struct Spec {
        pub sections: Vec<Sec>,
        pub imports: Vec<&'static str>,
        /// (Abschnittsindex, Offset im Abschnitt)
        pub entry: (usize, u32),
        pub subsystem: u16,
        pub signed: bool,
        pub overlay: Vec<u8>,
        /// als DLL (IMAGE_FILE_DLL) statt als Programm kennzeichnen
        pub dll: bool,
    }

    impl Default for Spec {
        fn default() -> Self {
            Spec { sections: vec![], imports: vec![], entry: (0, 0), subsystem: 3, signed: false, overlay: vec![], dll: false }
        }
    }

    /// Pseudozufällige (hoch-entropische) Bytes.
    pub fn noise(len: usize, seed: u64) -> Vec<u8> {
        let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        (0..len)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                (x >> 24) as u8
            })
            .collect()
    }

    /// Typischer, niedrig-entropischer „Code“.
    pub fn code_like(len: usize) -> Vec<u8> {
        (0..len).map(|i| [0x48u8, 0x89, 0xE5, 0x90, 0x31, 0xC0, 0xC3, 0x00][i % 8]).collect()
    }

    fn align(v: usize, a: usize) -> usize {
        v.div_ceil(a) * a
    }

    fn put16(b: &mut Vec<u8>, v: u16) {
        b.extend_from_slice(&v.to_le_bytes());
    }
    fn put32(b: &mut Vec<u8>, v: u32) {
        b.extend_from_slice(&v.to_le_bytes());
    }
    fn put64(b: &mut Vec<u8>, v: u64) {
        b.extend_from_slice(&v.to_le_bytes());
    }

    /// Import-Abschnitt (eine DLL) für die angegebene virtuelle Adresse.
    fn import_section(rva: u32, funcs: &[&str]) -> Vec<u8> {
        let n = funcs.len();
        let ilt_off = 40usize;
        let iat_off = ilt_off + (n + 1) * 8;
        let names_off = iat_off + (n + 1) * 8;
        let mut names = Vec::new();
        let mut name_rvas = Vec::new();
        for f in funcs {
            name_rvas.push(rva as usize + names_off + names.len());
            names.extend_from_slice(&0u16.to_le_bytes());
            names.extend_from_slice(f.as_bytes());
            names.push(0);
            if names.len() % 2 == 1 {
                names.push(0);
            }
        }
        let dll_off = names_off + names.len();
        let mut b = Vec::new();
        // Deskriptor
        put32(&mut b, rva + ilt_off as u32);
        put32(&mut b, 0);
        put32(&mut b, 0);
        put32(&mut b, rva + dll_off as u32);
        put32(&mut b, rva + iat_off as u32);
        b.extend_from_slice(&[0u8; 20]);
        for _ in 0..2 {
            for r in &name_rvas {
                put64(&mut b, *r as u64);
            }
            put64(&mut b, 0);
        }
        b.extend_from_slice(&names);
        b.extend_from_slice(b"kernel32.dll\0");
        b
    }

    pub fn build(spec: &Spec) -> Vec<u8> {
        struct S<'a> {
            name: &'a str,
            data: Vec<u8>,
            vsize: u32,
            flags: u32,
        }
        let mut secs: Vec<S> = spec.sections.iter().map(|s| S { name: s.name, data: s.data.clone(), vsize: s.vsize, flags: s.flags }).collect();
        // Virtuelle Adressen fortlaufend vergeben (jeder Abschnitt belegt ein Vielfaches von 0x1000)
        let span = |s: &S| align((s.vsize as usize).max(s.data.len()).max(1), 0x1000) as u32;
        let mut next_va = 0x1000u32 + secs.iter().map(&span).sum::<u32>();
        let mut import_dir = (0u32, 0u32);
        if !spec.imports.is_empty() {
            let data = import_section(next_va, &spec.imports);
            import_dir = (next_va, 40);
            secs.push(S { name: ".idata", data, vsize: 0, flags: INIT_DATA | MEM_READ });
            next_va += align(secs.last().map(|s| s.data.len()).unwrap_or(1).max(1), 0x1000) as u32;
        }
        let mut vas = Vec::new();
        let mut va = 0x1000u32;
        for s in &secs {
            vas.push(va);
            va += span(s);
        }

        let headers = 0x400usize;
        let mut raw_ptrs = Vec::new();
        let mut cursor = headers;
        for s in &secs {
            raw_ptrs.push(cursor);
            cursor += align(s.data.len(), 0x200);
        }
        let image_end = next_va;
        let entry_rva = if spec.entry.0 < vas.len() {
            vas[spec.entry.0] + spec.entry.1
        } else {
            next_va + 0x1000 * (spec.entry.0 - vas.len()) as u32 + spec.entry.1
        };

        let mut b = Vec::new();
        // DOS-Header
        b.extend_from_slice(b"MZ");
        b.resize(0x3C, 0);
        put32(&mut b, 0x80);
        b.resize(0x80, 0);
        b.extend_from_slice(b"PE\0\0");
        // COFF-Header
        put16(&mut b, 0x8664);
        put16(&mut b, secs.len() as u16);
        put32(&mut b, 0x5F00_0000);
        put32(&mut b, 0);
        put32(&mut b, 0);
        put16(&mut b, 240);
        put16(&mut b, if spec.dll { 0x2022 } else { 0x0022 });
        // Optional Header (PE32+)
        put16(&mut b, 0x20B);
        b.extend_from_slice(&[14, 0]);
        put32(&mut b, 0x200);
        put32(&mut b, 0x200);
        put32(&mut b, 0);
        put32(&mut b, entry_rva);
        put32(&mut b, 0x1000);
        put64(&mut b, 0x1_4000_0000);
        put32(&mut b, 0x1000);
        put32(&mut b, 0x200);
        for _ in 0..2 {
            put16(&mut b, 6);
            put16(&mut b, 0);
        }
        put16(&mut b, 6);
        put16(&mut b, 0);
        put32(&mut b, 0);
        put32(&mut b, image_end);
        put32(&mut b, headers as u32);
        put32(&mut b, 0);
        put16(&mut b, spec.subsystem);
        put16(&mut b, 0x8160);
        for v in [0x10_0000u64, 0x1000, 0x10_0000, 0x1000] {
            put64(&mut b, v);
        }
        put32(&mut b, 0);
        put32(&mut b, 16);
        // Datenverzeichnisse
        let overlay_start = cursor;
        let mut dirs = [(0u32, 0u32); 16];
        dirs[1] = import_dir;
        let cert_blob: Vec<u8> = {
            let mut c = Vec::new();
            put32(&mut c, 16);
            put16(&mut c, 0x0200);
            put16(&mut c, 0x0002);
            c.extend_from_slice(&[0xAB; 8]);
            c
        };
        if spec.signed {
            dirs[4] = ((overlay_start + spec.overlay.len()) as u32, cert_blob.len() as u32);
        }
        for (rva, size) in dirs {
            put32(&mut b, rva);
            put32(&mut b, size);
        }
        // Abschnittstabelle
        for (i, s) in secs.iter().enumerate() {
            let mut name = [0u8; 8];
            name[..s.name.len().min(8)].copy_from_slice(&s.name.as_bytes()[..s.name.len().min(8)]);
            b.extend_from_slice(&name);
            put32(&mut b, if s.vsize == 0 { s.data.len() as u32 } else { s.vsize });
            put32(&mut b, vas[i]);
            put32(&mut b, align(s.data.len(), 0x200) as u32);
            put32(&mut b, if s.data.is_empty() { 0 } else { raw_ptrs[i] as u32 });
            b.extend_from_slice(&[0u8; 12]);
            put32(&mut b, s.flags);
        }
        b.resize(headers, 0);
        for (i, s) in secs.iter().enumerate() {
            if s.data.is_empty() {
                continue;
            }
            b.resize(raw_ptrs[i], 0);
            b.extend_from_slice(&s.data);
            b.resize(raw_ptrs[i] + align(s.data.len(), 0x200), 0);
        }
        b.resize(overlay_start, 0);
        b.extend_from_slice(&spec.overlay);
        if spec.signed {
            b.extend_from_slice(&cert_blob);
        }
        b
    }

    /// Eine unauffällige Programmdatei mit vielen normalen Imports.
    pub fn benign() -> Spec {
        Spec {
            sections: vec![
                Sec { name: ".text", data: code_like(0x3000), vsize: 0, flags: CODE | MEM_EXEC | MEM_READ },
                Sec {
                    name: ".rdata",
                    data: b"Hallo Welt, normale Zeichenketten und Konfiguration.\0".repeat(80),
                    vsize: 0,
                    flags: INIT_DATA | MEM_READ,
                },
            ],
            imports: vec![
                "ExitProcess",
                "GetModuleHandleA",
                "GetLastError",
                "CreateFileW",
                "ReadFile",
                "WriteFile",
                "CloseHandle",
                "HeapAlloc",
                "HeapFree",
                "GetProcessHeap",
                "MultiByteToWideChar",
                "GetCommandLineW",
                "LoadLibraryA",
                "GetProcAddress",
                "Sleep",
                "GetTickCount",
                "QueryPerformanceCounter",
                "GetCurrentProcessId",
                "SetLastError",
                "FormatMessageW",
                "WaitForSingleObject",
                "CreateThread",
            ],
            entry: (0, 0),
            subsystem: 3,
            signed: false,
            overlay: vec![],
            dll: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testutil::*;
    use crate::filetype::{self, FileKind};
    use crate::heuristics;

    fn findings(name: &str, spec: &Spec) -> Vec<(&'static str, i32)> {
        let data = build(spec);
        assert_eq!(filetype::detect(name, &data), FileKind::Pe, "Der Builder muss ein erkennbares PE liefern");
        let ctx = heuristics::Context { file_name: name, ext: filetype::extension(name), kind: FileKind::Pe, size: data.len() as u64 };
        heuristics::analyze(&ctx, &data).into_iter().map(|f| (f.id, f.score)).collect()
    }

    fn ids(f: &[(&'static str, i32)]) -> Vec<&'static str> {
        f.iter().map(|(i, _)| *i).collect()
    }

    #[test]
    fn builder_output_parses_with_imports() {
        let data = build(&benign());
        let pe = goblin::pe::PE::parse(&data).expect("PE muss parsbar sein");
        assert_eq!(pe.sections.len(), 3);
        assert_eq!(pe.imports.len(), 22, "{:?}", pe.imports.iter().map(|i| i.name.to_string()).collect::<Vec<_>>());
    }

    #[test]
    fn benign_program_has_no_findings() {
        let f = findings("tool.exe", &benign());
        assert!(f.is_empty(), "{f:?}");
    }

    #[test]
    fn packed_program_scores_suspicious() {
        let spec = Spec {
            sections: vec![
                Sec { name: "UPX0", data: vec![], vsize: 0x20000, flags: CODE | MEM_EXEC | MEM_READ | MEM_WRITE },
                Sec { name: "UPX1", data: noise(0x4000, 7), vsize: 0, flags: CODE | MEM_EXEC | MEM_READ | MEM_WRITE },
            ],
            imports: vec!["LoadLibraryA", "GetProcAddress", "ExitProcess", "VirtualProtect"],
            entry: (1, 0x10),
            ..Spec::default()
        };
        let f = findings("update.exe", &spec);
        let have = ids(&f);
        for expected in ["pe.packer", "pe.section_wx", "pe.packed_code", "pe.few_imports"] {
            assert!(have.contains(&expected), "{expected} fehlt in {f:?}");
        }
        let total: i32 = f.iter().map(|(_, s)| s).sum();
        assert!((50..90).contains(&total), "{total}");
    }

    #[test]
    fn process_injection_imports_are_found() {
        let mut spec = benign();
        spec.imports.extend(["VirtualAllocEx", "WriteProcessMemory", "CreateRemoteThread", "OpenProcess"]);
        let f = findings("helper.exe", &spec);
        assert!(ids(&f).contains(&"pe.injection"), "{f:?}");
        let mut hollow = benign();
        hollow.imports.extend(["VirtualAllocEx", "WriteProcessMemory", "SetThreadContext", "NtUnmapViewOfSection", "ResumeThread"]);
        assert!(ids(&findings("h.exe", &hollow)).contains(&"pe.hollowing"));
    }

    #[test]
    fn api_combinations_count_less_in_dlls() {
        let mut exe = benign();
        exe.imports.extend(["VirtualAllocEx", "WriteProcessMemory", "CreateRemoteThread", "OpenProcess"]);
        let mut dll = benign();
        dll.dll = true;
        dll.imports = exe.imports.clone();
        let score_of = |f: &[(&'static str, i32)]| f.iter().find(|(id, _)| *id == "pe.injection").map(|(_, s)| *s);
        assert_eq!(score_of(&findings("tool.exe", &exe)), Some(35));
        // 35 * 0,4 = 14 – selbst auf der Stufe „Hoch“ (35) bleibt eine solche DLL unauffällig
        assert_eq!(score_of(&findings("helper.dll", &dll)), Some(14));
    }

    #[test]
    fn keylogger_downloader_combinations() {
        let mut spec = benign();
        spec.imports.extend(["SetWindowsHookExW", "GetAsyncKeyState", "InternetOpenA"]);
        assert!(ids(&findings("k.exe", &spec)).contains(&"pe.keylogger"));
        let mut dl = benign();
        dl.imports.extend(["URLDownloadToFileW", "ShellExecuteW"]);
        assert!(ids(&findings("d.exe", &dl)).contains(&"pe.downloader"));
    }

    #[test]
    fn entry_point_anomalies() {
        let mut spec = benign();
        spec.sections.push(Sec { name: ".data", data: vec![1; 0x400], vsize: 0, flags: INIT_DATA | MEM_READ | MEM_WRITE });
        spec.entry = (2, 0x10); // im .data-Abschnitt, der nicht ausführbar ist
        let f = findings("x.exe", &spec);
        assert!(ids(&f).contains(&"pe.entry_non_exec"), "{f:?}");
        let mut outside = benign();
        outside.entry = (7, 0);
        assert!(ids(&findings("y.exe", &outside)).contains(&"pe.entry_outside"));
    }

    #[test]
    fn signature_reduces_score_and_disguise_is_flagged() {
        let mut spec = benign();
        spec.signed = true;
        let f = findings("signed.exe", &spec);
        assert_eq!(ids(&f), vec!["pe.signed"], "{f:?}");
        // dasselbe Programm als „Foto“ getarnt
        let f = findings("urlaub.jpg", &benign());
        assert!(ids(&f).contains(&"file.disguised"), "{f:?}");
    }

    #[test]
    fn encrypted_overlay_and_unsigned_driver() {
        let mut spec = benign();
        spec.overlay = noise(300 * 1024, 3);
        assert!(ids(&findings("o.exe", &spec)).contains(&"pe.encrypted_overlay"));
        let mut drv = benign();
        drv.subsystem = 1;
        assert!(ids(&findings("d.sys", &drv)).contains(&"pe.driver_unsigned"));
    }

    #[test]
    fn truncated_pe_does_not_panic() {
        let data = build(&benign());
        for cut in [0x40usize, 0x90, 0x200, 0x500, 0x2000] {
            let ctx = heuristics::Context { file_name: "t.exe", ext: "exe".into(), kind: FileKind::Pe, size: cut as u64 };
            let _ = heuristics::analyze(&ctx, &data[..cut.min(data.len())]);
        }
    }
}
