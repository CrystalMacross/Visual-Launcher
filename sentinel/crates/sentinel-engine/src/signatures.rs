//! Signatur-Datenbank: Hash-Listen und Muster-Regeln.
//!
//! ## Regelformat (`*.json`)
//!
//! ```json
//! {
//!   "name": "Meine Regeln", "version": "1",
//!   "hashes": [ { "sha256": "…", "name": "Win.Trojan.Beispiel", "category": "trojan" } ],
//!   "rules": [ {
//!     "name": "Generic.Beispiel", "category": "script", "verdict": "suspicious",
//!     "condition": "any" | "all" | "at_least_N",
//!     "file_types": ["pe", "script", "text"], "min_size": 0, "max_size": 1048576,
//!     "strings": [
//!       { "kind": "ascii",  "pattern": "text" },
//!       { "kind": "nocase", "pattern": "Text ohne Groß/Klein" },
//!       { "kind": "wide",   "pattern": "UTF-16LE-Text" },
//!       { "kind": "hex",    "pattern": "4D 5A ?? ?? 50 45", "at_start": true }
//!     ]
//!   } ],
//!   "allow": [ { "sha256": "…" } ]
//! }
//! ```
//!
//! ## Hash-Listen (`*.hashes`)
//!
//! Textdateien mit einem SHA-256 pro Zeile (weitere Spalten/CSV werden ignoriert, es zählt das
//! erste 64-stellige Hex-Token). Kopfzeilen `# name: …` und `# category: …` sind optional.
//! So lassen sich öffentliche Listen (z. B. abuse.ch MalwareBazaar) direkt importieren.
//!
//! Alle Muster werden über zwei Aho-Corasick-Automaten in **einem** Durchlauf gesucht;
//! Hex-Muster mit Wildcards (`??`) werden über ihren längsten festen Abschnitt verankert und
//! danach vollständig geprüft.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use aho_corasick::{AhoCorasick, MatchKind};
use serde::Deserialize;

use crate::b64::decode as base64_decode;
use crate::error::{Error, Result};
use crate::filetype::FileKind;
use crate::hashing::{self, Sha256Bytes};
use crate::paths::DataPaths;
use crate::types::{Category, Verdict};
use crate::update::crypto::TrustStore;
use crate::update::manifest::PackKind;
use crate::update::store::{FeedStore, VerifiedSet};

const BUILTIN_JSON: &str = include_str!("../data/default_signatures.json");
const MIN_ANCHOR_LEN: usize = 4;
const MAX_STRINGS_PER_RULE: usize = 64;

fn default_malicious() -> Verdict {
    Verdict::Malicious
}
fn default_condition() -> String {
    "any".to_string()
}

#[derive(Debug, Deserialize)]
struct SigFile {
    #[serde(default)]
    name: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    hashes: Vec<HashEntry>,
    #[serde(default)]
    rules: Vec<RuleEntry>,
    #[serde(default)]
    allow: Vec<AllowEntry>,
}

#[derive(Debug, Deserialize)]
struct HashEntry {
    sha256: String,
    name: String,
    #[serde(default)]
    category: Category,
    #[serde(default = "default_malicious")]
    verdict: Verdict,
}

#[derive(Debug, Deserialize)]
struct AllowEntry {
    sha256: String,
}

#[derive(Debug, Deserialize)]
struct RuleEntry {
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    category: Category,
    #[serde(default = "default_malicious")]
    verdict: Verdict,
    #[serde(default = "default_condition")]
    condition: String,
    #[serde(default)]
    file_types: Vec<String>,
    #[serde(default)]
    min_size: Option<u64>,
    #[serde(default)]
    max_size: Option<u64>,
    strings: Vec<StringEntry>,
}

#[derive(Debug, Deserialize)]
struct StringEntry {
    kind: StringKind,
    /// Klartext-Muster (bzw. Hex-Text bei `kind: "hex"`).
    #[serde(default)]
    pattern: String,
    /// Alternative zu `pattern`: Muster als Base64. Die eingebauten Regeln nutzen das, damit weder
    /// die Regeldatei noch das Programm die Muster im Klartext enthalten (sonst würden Scanner –
    /// auch Sentinel selbst – diese Dateien als verdächtig melden).
    #[serde(default)]
    pattern_b64: Option<String>,
    #[serde(default)]
    at_start: bool,
}

#[derive(Debug, Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum StringKind {
    Hex,
    Ascii,
    Nocase,
    Wide,
}

#[derive(Debug, Clone, Copy)]
enum Cond {
    Any,
    All,
    AtLeast(u32),
}

impl Cond {
    fn parse(s: &str) -> Option<Cond> {
        match s.trim() {
            "any" => Some(Cond::Any),
            "all" => Some(Cond::All),
            other => other.strip_prefix("at_least_")?.parse().ok().map(Cond::AtLeast),
        }
    }
}

#[derive(Debug)]
struct Rule {
    name: Arc<str>,
    description: String,
    category: Category,
    verdict: Verdict,
    cond: Cond,
    classes: Vec<String>,
    min_size: u64,
    max_size: u64,
    n_strings: u32,
}

/// Vollständiges Muster mit Wildcard-Maske (`0xFF` = fest, `0x00` = beliebig).
#[derive(Debug)]
struct Masked {
    bytes: Vec<u8>,
    mask: Vec<u8>,
}

impl Masked {
    fn matches_at(&self, data: &[u8], start: usize) -> bool {
        let Some(end) = start.checked_add(self.bytes.len()) else { return false };
        if end > data.len() {
            return false;
        }
        data[start..end].iter().zip(self.bytes.iter().zip(self.mask.iter())).all(|(&d, (&b, &m))| d & m == b & m)
    }
}

#[derive(Debug)]
struct Anchor {
    rule: u32,
    string: u32,
    /// Position des Ankers innerhalb des vollständigen Musters.
    anchor_off: usize,
    at_start: bool,
    full: Option<Masked>,
}

/// Treffer einer Muster-Regel.
#[derive(Debug, Clone)]
pub struct RuleMatch {
    pub name: Arc<str>,
    pub description: String,
    pub category: Category,
    pub verdict: Verdict,
}

/// Treffer einer Hash-Signatur.
#[derive(Debug, Clone)]
pub struct HashHit {
    pub name: Arc<str>,
    pub category: Category,
    pub verdict: Verdict,
}

/// Woher eine Signaturquelle stammt (für die Anzeige).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Origin {
    /// Ins Programm eingebaut.
    Builtin,
    /// Signiertes Update-Paket.
    Feed,
    /// Externer Hash-Feed (nicht signiert, z. B. MalwareBazaar).
    External,
    /// Eigene Dateien im Signaturordner.
    #[default]
    User,
}

#[derive(Debug, Clone, Default)]
pub struct SourceInfo {
    pub name: String,
    pub rules: usize,
    pub hashes: usize,
    pub origin: Origin,
}

/// Das geladene signierte Update-Paket.
#[derive(Debug, Clone, Default)]
pub struct FeedSummary {
    pub name: String,
    pub channel: String,
    pub version: u64,
    /// Unix-Sekunden der Erstellung.
    pub created: i64,
    pub valid_until: Option<i64>,
    pub key_label: String,
    pub key_id: String,
    pub files: usize,
    pub rules: usize,
    pub hashes: usize,
    /// Das aktive Paket war unbrauchbar, das vorherige wird verwendet.
    pub fallback: bool,
}

#[derive(Debug, Clone, Default)]
pub struct DbInfo {
    /// Version der Basis-Regeln.
    pub version: String,
    pub rule_count: usize,
    pub hash_count: usize,
    pub allow_count: usize,
    pub sources: Vec<SourceInfo>,
    /// Das aktive signierte Update-Paket, falls eines installiert ist.
    pub feed: Option<FeedSummary>,
    /// Nicht-fatale Probleme beim Laden (defekte Regeln, unlesbare Dateien …).
    pub warnings: Vec<String>,
}

pub struct SignatureDb {
    hashes: HashMap<Sha256Bytes, u32>,
    hash_infos: Vec<HashHit>,
    allow: HashSet<Sha256Bytes>,
    rules: Vec<Rule>,
    ac_exact: Option<AhoCorasick>,
    anchors_exact: Vec<Anchor>,
    ac_nocase: Option<AhoCorasick>,
    anchors_nocase: Vec<Anchor>,
    info: DbInfo,
}

impl std::fmt::Debug for SignatureDb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignatureDb").field("info", &self.info).finish()
    }
}

/// Ergebnis von [`SignatureDbBuilder::add_feed_set`].
pub(crate) struct FeedLoad {
    pub summary: FeedSummary,
    pub errors: Vec<String>,
}

#[derive(Default)]
pub struct SignatureDbBuilder {
    hashes: HashMap<Sha256Bytes, u32>,
    hash_infos: Vec<HashHit>,
    allow: HashSet<Sha256Bytes>,
    rules: Vec<Rule>,
    pats_exact: Vec<Vec<u8>>,
    anchors_exact: Vec<Anchor>,
    pats_nocase: Vec<Vec<u8>>,
    anchors_nocase: Vec<Anchor>,
    info: DbInfo,
    origin: Origin,
}

impl SignatureDbBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Setzt die Herkunft für alle folgenden `add_*`-Aufrufe.
    pub fn set_origin(&mut self, origin: Origin) {
        self.origin = origin;
    }

    /// Fügt die eingebauten Regeln hinzu (Herkunft: eingebaut).
    pub fn add_builtin(&mut self) {
        let previous = std::mem::replace(&mut self.origin, Origin::Builtin);
        if let Err(e) = self.add_json("eingebaut", BUILTIN_JSON) {
            // Das darf nie passieren (Test sichert das ab); notfalls läuft die Engine ohne Regeln weiter.
            log::error!("Eingebaute Regeln defekt: {e}");
        }
        self.origin = previous;
    }

    fn warn(&mut self, source: &str, msg: impl AsRef<str>) {
        self.info.warnings.push(format!("{source}: {}", msg.as_ref()));
    }

    /// Fügt eine JSON-Regeldatei hinzu. Defekte Einzelregeln werden übersprungen (Warnung),
    /// ungültiges JSON ist ein Fehler.
    pub fn add_json(&mut self, source: &str, text: &str) -> Result<()> {
        let file: SigFile = serde_json::from_str(text).map_err(|e| Error::Signature { path: source.to_string(), message: e.to_string() })?;
        let mut src = SourceInfo { name: source.to_string(), origin: self.origin, ..SourceInfo::default() };
        if source == "eingebaut" && !file.version.is_empty() {
            self.info.version = file.version.clone();
        }
        if !file.name.is_empty() {
            src.name = format!("{} ({source})", file.name);
        }

        for h in file.hashes {
            match hashing::parse_sha256(&h.sha256) {
                Some(bytes) => {
                    let idx = self.hash_infos.len() as u32;
                    self.hash_infos.push(HashHit { name: Arc::from(h.name.as_str()), category: h.category, verdict: h.verdict });
                    self.hashes.insert(bytes, idx);
                    src.hashes += 1;
                }
                None => self.warn(source, format!("ungültiger SHA-256-Hash „{}“", h.sha256)),
            }
        }
        for a in file.allow {
            match hashing::parse_sha256(&a.sha256) {
                Some(bytes) => {
                    self.allow.insert(bytes);
                }
                None => self.warn(source, format!("ungültiger Allow-Hash „{}“", a.sha256)),
            }
        }
        for r in file.rules {
            let name = r.name.clone();
            match self.add_rule(r) {
                Ok(()) => src.rules += 1,
                Err(msg) => self.warn(source, format!("Regel „{name}“ übersprungen: {msg}")),
            }
        }
        self.info.sources.push(src);
        Ok(())
    }

    fn add_rule(&mut self, r: RuleEntry) -> std::result::Result<(), String> {
        if r.strings.is_empty() {
            return Err("keine Strings".into());
        }
        if r.strings.len() > MAX_STRINGS_PER_RULE {
            return Err(format!("mehr als {MAX_STRINGS_PER_RULE} Strings"));
        }
        let cond = Cond::parse(&r.condition).ok_or_else(|| format!("unbekannte Bedingung „{}“", r.condition))?;
        let rule_idx = self.rules.len() as u32;

        // Erst alles kompilieren, dann einfügen – eine fehlerhafte Regel hinterlässt keine Reste.
        struct Compiled {
            nocase: bool,
            anchor_bytes: Vec<u8>,
            anchor: Anchor,
        }
        let mut compiled = Vec::new();
        for (i, s) in r.strings.iter().enumerate() {
            let string_idx = i as u32;
            let pattern: String = match &s.pattern_b64 {
                Some(b64) => {
                    let raw = base64_decode(b64).ok_or_else(|| "pattern_b64 ist kein gültiges Base64".to_string())?;
                    String::from_utf8(raw).map_err(|_| "pattern_b64 ist kein UTF-8-Text".to_string())?
                }
                None => s.pattern.clone(),
            };
            let (bytes, mask, nocase): (Vec<u8>, Vec<u8>, bool) = match s.kind {
                StringKind::Ascii => (pattern.as_bytes().to_vec(), vec![0xFF; pattern.len()], false),
                StringKind::Nocase => (pattern.as_bytes().to_vec(), vec![0xFF; pattern.len()], true),
                StringKind::Wide => {
                    let w: Vec<u8> = pattern.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
                    let len = w.len();
                    (w, vec![0xFF; len], false)
                }
                StringKind::Hex => {
                    let (b, m) = parse_hex_pattern(&pattern)?;
                    (b, m, false)
                }
            };
            if bytes.len() < MIN_ANCHOR_LEN {
                return Err(format!("Muster Nr. {} ist zu kurz (mindestens {MIN_ANCHOR_LEN} Bytes)", i + 1));
            }
            // längster fester Abschnitt als Anker
            let (anchor_off, anchor_len) = longest_fixed_run(&mask);
            if anchor_len < MIN_ANCHOR_LEN {
                return Err(format!("Muster Nr. {} braucht mindestens {MIN_ANCHOR_LEN} feste Bytes in Folge", i + 1));
            }
            let has_wildcards = mask.iter().any(|&m| m != 0xFF);
            let anchor_bytes = bytes[anchor_off..anchor_off + anchor_len].to_vec();
            let full = if has_wildcards || anchor_len != bytes.len() { Some(Masked { bytes, mask }) } else { None };
            compiled.push(Compiled {
                nocase,
                anchor_bytes,
                anchor: Anchor { rule: rule_idx, string: string_idx, anchor_off, at_start: s.at_start, full },
            });
        }

        for c in compiled {
            if c.nocase {
                self.pats_nocase.push(c.anchor_bytes);
                self.anchors_nocase.push(c.anchor);
            } else {
                self.pats_exact.push(c.anchor_bytes);
                self.anchors_exact.push(c.anchor);
            }
        }
        self.rules.push(Rule {
            name: Arc::from(r.name.as_str()),
            description: r.description,
            category: r.category,
            verdict: r.verdict,
            cond,
            classes: r.file_types.iter().map(|s| s.to_ascii_lowercase()).collect(),
            min_size: r.min_size.unwrap_or(0),
            max_size: r.max_size.unwrap_or(u64::MAX),
            n_strings: r.strings.len() as u32,
        });
        Ok(())
    }

    /// Fügt eine Hash-Liste (`*.hashes`) hinzu und gibt die Anzahl importierter Hashes zurück.
    pub fn add_hash_list(&mut self, source: &str, text: &str) -> usize {
        let (name, category) = hash_list_meta(text);
        let name: Arc<str> = Arc::from(name.unwrap_or_else(|| source.to_string()).as_str());
        let idx = self.hash_infos.len() as u32;
        self.hash_infos.push(HashHit { name, category, verdict: Verdict::Malicious });
        let before = self.hashes.len();
        for h in hash_lines(text) {
            self.hashes.entry(h).or_insert(idx);
        }
        let added = self.hashes.len() - before;
        self.info.sources.push(SourceInfo { name: source.to_string(), rules: 0, hashes: added, origin: self.origin });
        added
    }

    /// Lädt alle `*.json`/`*.hashes`/`*.txt`/`*.csv` aus einem Ordner (alphabetisch).
    pub fn add_dir(&mut self, dir: &Path) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        let mut files: Vec<_> = entries.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_file()).collect();
        files.sort();
        for path in files {
            let label = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
            match ext.as_str() {
                "json" => match std::fs::read_to_string(&path) {
                    Ok(text) => {
                        if let Err(e) = self.add_json(&label, &text) {
                            self.warn(&label, e.to_string());
                        }
                    }
                    Err(e) => self.warn(&label, format!("nicht lesbar: {e}")),
                },
                "hashes" | "txt" | "csv" => match std::fs::read_to_string(&path) {
                    Ok(text) => {
                        self.add_hash_list(&label, &text);
                    }
                    Err(e) => self.warn(&label, format!("nicht lesbar: {e}")),
                },
                _ => {}
            }
        }
    }

    /// Lädt ein geprüftes Update-Paket. Fatale Probleme (Datei verändert, kein gültiges JSON)
    /// kommen in `errors` zurück; die übrigen Dateien werden trotzdem geladen.
    pub(crate) fn add_feed_set(&mut self, set: &VerifiedSet, fallback: bool) -> FeedLoad {
        let previous_origin = std::mem::replace(&mut self.origin, Origin::Feed);
        let m = &set.manifest;
        let mut summary = FeedSummary {
            name: m.name.clone(),
            channel: m.channel.clone(),
            version: m.version,
            created: m.created,
            valid_until: m.valid_until,
            key_label: set.key.label.clone(),
            key_id: set.key.id.clone(),
            files: m.files.len(),
            fallback,
            ..FeedSummary::default()
        };
        let mut errors = Vec::new();
        for f in &m.files {
            let label = format!("Update: {}", f.name);
            let text = match set.read_file(f).map(String::from_utf8) {
                Ok(Ok(text)) => text,
                Ok(Err(_)) => {
                    errors.push(format!("{label}: kein gültiger UTF-8-Text"));
                    continue;
                }
                Err(e) => {
                    errors.push(format!("{label}: {e}"));
                    continue;
                }
            };
            match f.kind {
                PackKind::Rules => match self.add_json(&label, &text) {
                    Ok(()) => {
                        if let Some(src) = self.info.sources.last() {
                            summary.rules += src.rules;
                            summary.hashes += src.hashes;
                        }
                    }
                    Err(e) => errors.push(e.to_string()),
                },
                PackKind::Hashes => summary.hashes += self.add_hash_list(&label, &text),
            }
        }
        self.origin = previous_origin;
        FeedLoad { summary, errors }
    }

    pub fn build(mut self) -> SignatureDb {
        let build_ac = |pats: &[Vec<u8>], nocase: bool| -> Option<AhoCorasick> {
            if pats.is_empty() {
                return None;
            }
            AhoCorasick::builder().match_kind(MatchKind::Standard).ascii_case_insensitive(nocase).build(pats).ok()
        };
        let ac_exact = build_ac(&self.pats_exact, false);
        let ac_nocase = build_ac(&self.pats_nocase, true);
        if ac_exact.is_none() && !self.pats_exact.is_empty() {
            self.warn("intern", "Automat für exakte Muster konnte nicht gebaut werden");
        }
        self.info.rule_count = self.rules.len();
        self.info.hash_count = self.hashes.len();
        self.info.allow_count = self.allow.len();
        SignatureDb {
            hashes: self.hashes,
            hash_infos: self.hash_infos,
            allow: self.allow,
            rules: self.rules,
            ac_exact,
            anchors_exact: self.anchors_exact,
            ac_nocase,
            anchors_nocase: self.anchors_nocase,
            info: self.info,
        }
    }
}

fn longest_fixed_run(mask: &[u8]) -> (usize, usize) {
    let (mut best_off, mut best_len) = (0, 0);
    let (mut cur_off, mut cur_len) = (0, 0);
    for (i, &m) in mask.iter().enumerate() {
        if m == 0xFF {
            if cur_len == 0 {
                cur_off = i;
            }
            cur_len += 1;
            if cur_len > best_len {
                best_off = cur_off;
                best_len = cur_len;
            }
        } else {
            cur_len = 0;
        }
    }
    (best_off, best_len)
}

/// `4D 5A ?? ?? 50 45` oder `4D5A????5045`.
fn parse_hex_pattern(s: &str) -> std::result::Result<(Vec<u8>, Vec<u8>), String> {
    let compact: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() || !compact.len().is_multiple_of(2) {
        return Err(format!("Hex-Muster „{s}“ hat eine ungerade Länge"));
    }
    let mut bytes = Vec::with_capacity(compact.len() / 2);
    let mut mask = Vec::with_capacity(compact.len() / 2);
    for pair in compact.chunks(2) {
        if pair[0] == '?' && pair[1] == '?' {
            bytes.push(0);
            mask.push(0x00);
        } else {
            let hi = pair[0].to_digit(16).ok_or_else(|| format!("ungültiges Hex-Zeichen „{}“", pair[0]))?;
            let lo = pair[1].to_digit(16).ok_or_else(|| format!("ungültiges Hex-Zeichen „{}“", pair[1]))?;
            bytes.push((hi << 4 | lo) as u8);
            mask.push(0xFF);
        }
    }
    Ok((bytes, mask))
}

pub struct ParsedHashList {
    pub name: Option<String>,
    pub category: Category,
    pub hashes: Vec<Sha256Bytes>,
}

/// Kopfzeilen `# name: …` und `# category: …` (die letzte gewinnt).
fn hash_list_meta(text: &str) -> (Option<String>, Category) {
    let mut name = None;
    let mut category = Category::Trojan;
    for line in text.lines().map(str::trim).filter(|l| l.starts_with('#')) {
        let comment = line.trim_start_matches('#').trim();
        if let Some(v) = comment.strip_prefix("name:") {
            name = Some(v.trim().to_string());
        } else if let Some(v) = comment.strip_prefix("category:")
            && let Ok(c) = serde_json::from_str::<Category>(&format!("\"{}\"", v.trim()))
        {
            category = c;
        }
    }
    (name, category)
}

/// Alle Hashes einer Liste, ohne sie vorher zu sammeln (große Feeds).
fn hash_lines(text: &str) -> impl Iterator<Item = Sha256Bytes> + '_ {
    text.lines().filter_map(|line| {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            return None;
        }
        line.split(|c: char| c == ',' || c == ';' || c.is_whitespace())
            .map(|t| t.trim_matches(|c| c == '"' || c == '\''))
            .find(|t| t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit()))
            .and_then(hashing::parse_sha256)
    })
}

/// Liest eine Hash-Liste (siehe Modul-Doku). Zeilen ohne 64-stelligen Hex-Hash werden ignoriert.
pub fn parse_hash_list(text: &str) -> ParsedHashList {
    let (name, category) = hash_list_meta(text);
    ParsedHashList { name, category, hashes: hash_lines(text).collect() }
}

/// Schreibt aus beliebigem Listentext eine saubere `.hashes`-Datei (für `sentinel-cli sigs import`).
pub fn normalize_hash_list(text: &str, name: &str, category: Category) -> (String, usize) {
    let parsed = parse_hash_list(text);
    let cat = serde_json::to_string(&category).unwrap_or_else(|_| "\"trojan\"".into());
    let mut out = format!("# name: {name}\n# category: {}\n", cat.trim_matches('"'));
    let mut seen = HashSet::new();
    let mut n = 0;
    for h in parsed.hashes {
        if seen.insert(h) {
            out.push_str(&hashing::to_hex(&h));
            out.push('\n');
            n += 1;
        }
    }
    (out, n)
}

impl SignatureDb {
    /// Nur die eingebauten Regeln.
    pub fn builtin() -> SignatureDb {
        let mut b = SignatureDbBuilder::new();
        b.add_builtin();
        b.build()
    }

    pub fn empty() -> SignatureDb {
        SignatureDbBuilder::new().build()
    }

    /// Eingebaute Regeln plus alle `*.json`/`*.hashes` aus `user_dir`.
    pub fn load(user_dir: Option<&Path>) -> SignatureDb {
        let mut b = SignatureDbBuilder::new();
        b.add_builtin();
        b.set_origin(Origin::User);
        if let Some(dir) = user_dir {
            b.add_dir(dir);
        }
        b.build()
    }

    /// Die vollständige Datenbank der Anwendung: eingebaute Regeln, das signierte Update-Paket
    /// (nur mit gültiger Signatur), externe Hash-Feeds und eigene Dateien im Signaturordner.
    pub fn load_for(paths: &DataPaths) -> SignatureDb {
        let mut b = SignatureDbBuilder::new();
        b.add_builtin();

        let trust = TrustStore::load(paths);
        let store = FeedStore::new(paths);
        let mut warnings = trust.warnings.clone();
        if let Some((set, fallback)) = store.open_active(&trust, &mut warnings) {
            let load = b.add_feed_set(&set, fallback);
            warnings.extend(load.errors);
            b.info.feed = Some(load.summary);
        }
        for w in warnings {
            b.warn("Update", w);
        }

        b.set_origin(Origin::External);
        b.add_dir(&store.external_dir());
        b.set_origin(Origin::User);
        b.add_dir(&paths.signatures_dir());
        b.build()
    }

    pub fn info(&self) -> &DbInfo {
        &self.info
    }

    pub fn lookup_hash(&self, digest: &Sha256Bytes) -> Option<HashHit> {
        self.hashes.get(digest).map(|&i| self.hash_infos[i as usize].clone())
    }

    pub fn is_allowed(&self, digest: &Sha256Bytes) -> bool {
        self.allow.contains(digest)
    }

    /// Sucht alle Muster-Regeln in `data`. `size` ist die tatsächliche Dateigröße (bei Teil-Scans
    /// größer als `data.len()`).
    pub fn scan(&self, data: &[u8], kind: FileKind, size: u64) -> Vec<RuleMatch> {
        if self.rules.is_empty() {
            return Vec::new();
        }
        let mut hits: HashMap<u32, u64> = HashMap::new();
        for (ac, anchors) in [(&self.ac_exact, &self.anchors_exact), (&self.ac_nocase, &self.anchors_nocase)] {
            let Some(ac) = ac else { continue };
            for m in ac.find_overlapping_iter(data) {
                let a = &anchors[m.pattern().as_usize()];
                let Some(start) = m.start().checked_sub(a.anchor_off) else { continue };
                if a.at_start && start != 0 {
                    continue;
                }
                if let Some(full) = &a.full
                    && !full.matches_at(data, start)
                {
                    continue;
                }
                *hits.entry(a.rule).or_default() |= 1u64 << a.string;
            }
        }
        let class = kind.class();
        let mut out = Vec::new();
        let mut ids: Vec<_> = hits.into_iter().collect();
        ids.sort_unstable_by_key(|(id, _)| *id);
        for (id, mask) in ids {
            let rule = &self.rules[id as usize];
            if size < rule.min_size || size > rule.max_size {
                continue;
            }
            if !rule.classes.is_empty() && !rule.classes.iter().any(|c| c == "any" || c == class) {
                continue;
            }
            let count = mask.count_ones();
            let ok = match rule.cond {
                Cond::Any => count >= 1,
                Cond::All => count == rule.n_strings,
                Cond::AtLeast(k) => count >= k,
            };
            if ok {
                out.push(RuleMatch {
                    name: rule.name.clone(),
                    description: rule.description.clone(),
                    category: rule.category,
                    verdict: rule.verdict,
                });
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heuristics::util::obf_str;
    use crate::testfiles;

    #[test]
    fn builtin_loads_without_warnings() {
        let db = SignatureDb::builtin();
        assert!(db.info().warnings.is_empty(), "{:?}", db.info().warnings);
        assert!(db.info().rule_count >= 6);
        assert_eq!(db.info().hash_count, 1);
    }

    #[test]
    fn eicar_rule_and_hash_agree() {
        let db = SignatureDb::builtin();
        let eicar = testfiles::eicar();
        let hits = db.scan(eicar.as_bytes(), FileKind::Text, eicar.len() as u64);
        assert!(hits.iter().any(|h| &*h.name == "EICAR-Test-File"));
        // der bekannte SHA-256 der EICAR-Datei ist als Hash-Signatur hinterlegt
        let digest = hashing::sha256(eicar.as_bytes());
        assert!(db.lookup_hash(&digest).is_some(), "EICAR-Hash fehlt/falsch: {}", hashing::to_hex(&digest));
    }

    #[test]
    fn base64_patterns_and_builtin_rules_work() {
        assert_eq!(base64_decode("SGFsbG8gV2VsdCE=").unwrap(), b"Hallo Welt!");
        assert!(base64_decode("kein base64!").is_none());
        let db = SignatureDb::builtin();
        // Lösegeld-Notiz: mindestens drei Formulierungen, nur in kleinen Text-/HTML-Dateien
        let note = obf_str!(
            "ATTENTION! Your files have been encrypted. To decrypt your files you need the decryption key.\nPay the ransom in Bitcoin address 1abc. Open the .onion page."
        );
        let hits = db.scan(note.as_bytes(), FileKind::Text, note.len() as u64);
        assert!(hits.iter().any(|h| &*h.name == "Generic.RansomNote"), "{hits:?}");
        let harmless = b"Notizen: Der Schluessel liegt im Tresor. Dateien verschluesseln wir mit dem Tool.";
        assert!(db.scan(harmless, FileKind::Text, harmless.len() as u64).is_empty());
        // Webshell
        let shell = obf_str!("<?php @eval($_POST['x']); ?>");
        assert!(db.scan(shell.as_bytes(), FileKind::Script(crate::filetype::ScriptLang::Php), 28).iter().any(|h| &*h.name == "Generic.Webshell.PHP"));
        // Miner-Konfiguration
        let cfg = obf_str!(r#"{"algo": "rx/0", "url": "stratum+tcp://pool.example:3333"}"#);
        assert!(db.scan(cfg.as_bytes(), FileKind::Text, cfg.len() as u64).iter().any(|h| &*h.name == "Generic.Coinminer.Config"));
        // Credential-Dumper-Befehle (nur in PE/Skript)
        let cmds = obf_str!("privilege::debug\nsekurlsa::logonpasswords\n");
        assert!(
            db.scan(cmds.as_bytes(), FileKind::Script(crate::filetype::ScriptLang::PowerShell), 40).iter().any(|h| h.category == Category::HackTool)
        );
        assert!(db.scan(cmds.as_bytes(), FileKind::Text, 40).is_empty());
    }

    #[test]
    fn eicar_inside_larger_file_is_not_flagged() {
        let db = SignatureDb::builtin();
        let mut doc = b"Dieser Text erklaert die Testdatei:\n".to_vec();
        doc.extend_from_slice(testfiles::eicar().as_bytes());
        doc.extend_from_slice(b"\nEnde der Erklaerung, mehr als 128 Bytes lang genug, damit die Groessenregel greift........");
        let hits = db.scan(&doc, FileKind::Text, doc.len() as u64);
        assert!(!hits.iter().any(|h| &*h.name == "EICAR-Test-File"));
    }

    #[test]
    fn wildcard_hex_and_conditions() {
        let json = r#"{"rules":[{
            "name":"T.Wild","condition":"all","strings":[
              {"kind":"hex","pattern":"DE AD ?? EF 01 02 03"},
              {"kind":"nocase","pattern":"HeLLo World"}]}]}"#;
        let mut b = SignatureDbBuilder::new();
        b.add_json("test", json).unwrap();
        let db = b.build();
        assert!(db.info().warnings.is_empty());

        let mut data = b"xx hello WORLD yy".to_vec();
        data.extend_from_slice(&[0xDE, 0xAD, 0x99, 0xEF, 0x01, 0x02, 0x03]);
        assert_eq!(db.scan(&data, FileKind::Binary, data.len() as u64).len(), 1);

        // Wildcard-Byte darf beliebig sein, feste Bytes nicht
        let mut bad = b"hello world ".to_vec();
        bad.extend_from_slice(&[0xDE, 0xAD, 0x99, 0xEE, 0x01, 0x02, 0x03]);
        assert!(db.scan(&bad, FileKind::Binary, bad.len() as u64).is_empty());

        // nur einer von zwei Strings -> "all" nicht erfüllt
        assert!(db.scan(b"hello world", FileKind::Binary, 11).is_empty());
    }

    #[test]
    fn wide_strings_and_file_type_filter() {
        let json = r#"{"rules":[{"name":"T.Wide","file_types":["pe"],"strings":[{"kind":"wide","pattern":"evilstring"}]}]}"#;
        let mut b = SignatureDbBuilder::new();
        b.add_json("test", json).unwrap();
        let db = b.build();
        let wide: Vec<u8> = "xxevilstringxx".encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        assert_eq!(db.scan(&wide, FileKind::Pe, wide.len() as u64).len(), 1);
        assert!(db.scan(&wide, FileKind::Text, wide.len() as u64).is_empty());
    }

    #[test]
    fn broken_rules_become_warnings_not_errors() {
        let json = r#"{"hashes":[{"sha256":"nope","name":"x"}],"rules":[
            {"name":"zu kurz","strings":[{"kind":"ascii","pattern":"ab"}]},
            {"name":"ungerade","strings":[{"kind":"hex","pattern":"ABC"}]},
            {"name":"bedingung","condition":"viele","strings":[{"kind":"ascii","pattern":"abcdef"}]},
            {"name":"ok","strings":[{"kind":"ascii","pattern":"abcdef"}]}]}"#;
        let mut b = SignatureDbBuilder::new();
        b.add_json("t", json).unwrap();
        let db = b.build();
        assert_eq!(db.info().rule_count, 1);
        assert_eq!(db.info().warnings.len(), 4, "{:?}", db.info().warnings);
        assert!(SignatureDbBuilder::new().add_json("t", "{kaputt").is_err());
    }

    #[test]
    fn hash_list_import_formats() {
        let h1 = hashing::to_hex(&hashing::sha256(b"one"));
        let h2 = hashing::to_hex(&hashing::sha256(b"two"));
        let text =
            format!("# name: Test-Liste\n# category: ransomware\n{h1}\n\"2024-01-01 00:00:00\",\"{h2}\",\"md5\",\"foo\"\nkein hash hier\n{h1}\n");
        let mut b = SignatureDbBuilder::new();
        let n = b.add_hash_list("liste.hashes", &text);
        assert_eq!(n, 2);
        let db = b.build();
        let hit = db.lookup_hash(&hashing::sha256(b"two")).unwrap();
        assert_eq!(&*hit.name, "Test-Liste");
        assert_eq!(hit.category, Category::Ransomware);
        assert!(db.lookup_hash(&hashing::sha256(b"three")).is_none());

        let (normalized, count) = normalize_hash_list(&text, "X", Category::Miner);
        assert_eq!(count, 2);
        assert!(normalized.contains("# category: miner"));
    }
}
