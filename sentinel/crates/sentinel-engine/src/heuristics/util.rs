use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

use aho_corasick::{AhoCorasick, MatchKind};

/// Shannon-Entropie in Bit pro Byte (0.0 – 8.0).
pub fn entropy(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    let mut counts = [0u32; 256];
    for &b in data {
        counts[b as usize] += 1;
    }
    let n = data.len() as f64;
    counts
        .iter()
        .filter(|&&c| c > 0)
        .map(|&c| {
            let p = f64::from(c) / n;
            -p * p.log2()
        })
        .sum()
}

/// Dekodiert Skripttext: UTF-8 (mit/ohne BOM) sowie UTF-16 (mit BOM oder erkennbar an NUL-Bytes).
pub fn text_view(data: &[u8], limit: usize) -> Cow<'_, str> {
    let data = &data[..data.len().min(limit)];
    let utf16 = |bytes: &[u8], le: bool| -> String {
        let (pairs, _) = bytes.as_chunks::<2>();
        let units: Vec<u16> = pairs.iter().map(|c| if le { u16::from_le_bytes(*c) } else { u16::from_be_bytes(*c) }).collect();
        String::from_utf16_lossy(&units)
    };
    if data.starts_with(&[0xFF, 0xFE]) {
        return Cow::Owned(utf16(&data[2..], true));
    }
    if data.starts_with(&[0xFE, 0xFF]) {
        return Cow::Owned(utf16(&data[2..], false));
    }
    if data.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(&data[3..]);
    }
    if data.len() >= 8 && data[1] == 0 && data[3] == 0 && data[5] == 0 && data[0] != 0 && data[2] != 0 {
        return Cow::Owned(utf16(data, true));
    }
    String::from_utf8_lossy(data)
}

/// `count` Treffer in `len` Bytes: mindestens `min_count` und mindestens `per_kb` je Kilobyte.
/// Verhindert, dass große, legitime Bibliotheken wegen vereinzelter Treffer auffallen.
pub fn dense(count: u32, len: usize, min_count: u32, per_kb: f64) -> bool {
    count >= min_count && f64::from(count) * 1024.0 >= len as f64 * per_kb
}

/// Länge des längsten zusammenhängenden Base64-artigen Abschnitts.
pub fn longest_base64_run(text: &[u8]) -> usize {
    let (mut best, mut cur) = (0usize, 0usize);
    for &b in text {
        if b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'=' {
            cur += 1;
            best = best.max(cur);
        } else {
            cur = 0;
        }
    }
    best
}

/// Schlüssel, mit dem die Erkennungsmuster im Programmcode verschleiert werden. Ohne das würde ein
/// Virenscanner (auch dieser) die eigene Binärdatei wegen der Muster als Schadsoftware melden.
pub const OBF_KEY: u8 = 0x5A;

/// Verschleierte Zeichenkette (zur Compile-Zeit XOR-kodiert).
pub const fn enc<const N: usize>(s: &str) -> [u8; N] {
    let b = s.as_bytes();
    let mut out = [0u8; N];
    let mut i = 0;
    while i < N {
        out[i] = b[i] ^ OBF_KEY;
        i += 1;
    }
    out
}

/// Entschlüsselt zur Laufzeit. `black_box` verhindert, dass der Optimierer die Entschlüsselung zur
/// Compile-Zeit auswertet und den Klartext wieder im Binary ablegt.
pub fn deobf(encoded: &[u8]) -> Vec<u8> {
    std::hint::black_box(encoded).iter().map(|b| b ^ OBF_KEY).collect()
}

pub type ObfEntry = (&'static [u8], &'static str);

/// Nur für Tests: Beispieltexte mit typischen Schadsoftware-Befehlen liegen im Test-Programm verschleiert. Sonst
/// könnte ein Echtzeit-Virenscanner (z. B. Windows Defender) das Test-Binary als Schadsoftware einstufen und löschen.
#[cfg(test)]
macro_rules! obf_str {
    ($text:literal) => {{
        static ENCODED: [u8; $text.len()] = $crate::heuristics::util::enc::<{ $text.len() }>($text);
        String::from_utf8($crate::heuristics::util::deobf(&ENCODED)).expect("Testtext ist UTF-8")
    }};
}
#[cfg(test)]
pub(crate) use obf_str;

/// Definiert eine statische Mustertabelle `(Muster, Schlüssel)`, deren Muster nicht im Klartext
/// im Binary landen.
macro_rules! obf_table {
    ($name:ident, [ $( ($p:literal, $k:literal) ),* $(,)? ]) => {
        static $name: &[$crate::heuristics::util::ObfEntry] = &[
            $( (&$crate::heuristics::util::enc::<{ $p.len() }>($p), $k) ),*
        ];
    };
}
pub(crate) use obf_table;

/// Vorkompilierte Tabelle `(Muster, Schlüssel)` → Aho-Corasick (ohne Groß-/Kleinschreibung).
pub struct Table {
    ac: AhoCorasick,
    keys: Vec<&'static str>,
}

impl Table {
    pub fn build(entries: &'static [ObfEntry], also_wide: bool) -> Table {
        let mut pats: Vec<Vec<u8>> = Vec::new();
        let mut keys = Vec::new();
        for (enc_pattern, k) in entries {
            let plain: Vec<u8> = deobf(enc_pattern);
            if also_wide {
                let text = String::from_utf8_lossy(&plain).into_owned();
                pats.push(plain);
                keys.push(*k);
                pats.push(text.encode_utf16().flat_map(|u| u.to_le_bytes()).collect());
                keys.push(*k);
            } else {
                pats.push(plain);
                keys.push(*k);
            }
        }
        let ac = AhoCorasick::builder()
            .ascii_case_insensitive(true)
            .match_kind(MatchKind::Standard)
            .build(&pats)
            .expect("Tabellenmuster müssen gültig sein");
        Table { ac, keys }
    }

    pub fn scan(&self, data: &[u8]) -> Hits {
        let mut map: HashMap<&'static str, u32> = HashMap::new();
        for m in self.ac.find_overlapping_iter(data) {
            *map.entry(self.keys[m.pattern().as_usize()]).or_default() += 1;
        }
        Hits(map)
    }
}

/// Anzahl der Treffer je Schlüssel.
pub struct Hits(pub HashMap<&'static str, u32>);

impl Hits {
    pub fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }
    pub fn count(&self, key: &str) -> u32 {
        self.0.get(key).copied().unwrap_or(0)
    }
    pub fn any(&self, keys: &[&str]) -> bool {
        keys.iter().any(|k| self.has(k))
    }
}

/// Hilfsmakro: einmalig gebaute statische Tabelle.
pub fn cached<'a>(cell: &'a OnceLock<Table>, entries: &'static [ObfEntry], wide: bool) -> &'a Table {
    cell.get_or_init(|| Table::build(entries, wide))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entropy_bounds() {
        assert_eq!(entropy(&[0u8; 1000]), 0.0);
        let all: Vec<u8> = (0..=255u8).cycle().take(4096).collect();
        assert!((entropy(&all) - 8.0).abs() < 1e-9);
    }

    #[test]
    fn utf16_scripts_are_decoded() {
        let mut v = vec![0xFF, 0xFE];
        v.extend("Write-Host hi".encode_utf16().flat_map(|u| u.to_le_bytes()));
        assert_eq!(text_view(&v, 1000), "Write-Host hi");
        let no_bom: Vec<u8> = "powershell -enc".encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        assert_eq!(text_view(&no_bom, 1000), "powershell -enc");
    }

    #[test]
    fn base64_run() {
        assert_eq!(longest_base64_run(b"ab cd+/= ef"), 5);
    }
}
