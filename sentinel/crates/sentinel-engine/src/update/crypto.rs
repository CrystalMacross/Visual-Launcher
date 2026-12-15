//! Ed25519-Signaturen für Update-Pakete und die Liste vertrauenswürdiger Schlüssel.
//!
//! Vertrauensmodell: Ein Update wird nur installiert, wenn sein Manifest von einem Schlüssel aus
//! der Vertrauensliste signiert wurde. Die Liste besteht aus den **in das Programm eingebauten**
//! Schlüsseln (`data/trusted_keys.json`) und den vom Anwender hinzugefügten Schlüsseln
//! (`<Datenordner>/trusted_keys.json`). Ist die Liste leer, sind Updates abgeschaltet und es findet
//! kein Netzwerkverkehr statt.
//!
//! Signiert wird `"sentinel-update-v1\n" ‖ Bytes von manifest.json`. Das Manifest enthält die
//! SHA-256-Summen aller Dateien; damit sind auch alle Dateien abgesichert. TLS ist für die
//! Integrität nicht nötig (es schützt nur die Privatsphäre).

use std::path::Path;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};

use super::error::{UpdateError, UpdateResult};
use crate::paths::{DataPaths, write_atomic};
use crate::{b64, hashing};

/// Domänentrenner: Eine Update-Signatur kann nie für etwas anderes gelten (und umgekehrt).
const SIGN_CONTEXT: &[u8] = b"sentinel-update-v1\n";
const EMBEDDED_KEYS: &str = include_str!("../../data/trusted_keys.json");
const MAX_SIGNATURE_FILE: usize = 4096;

pub const SIGNATURE_FORMAT: &str = "sentinel-signature-1";
pub const ALGORITHM: &str = "ed25519";

/// Inhalt von `manifest.sig`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignatureFile {
    pub format: String,
    pub algorithm: String,
    pub key_id: String,
    /// Base64 der 64 Signaturbytes.
    pub signature: String,
}

/// Ein Schlüssel, dem Updates vertraut wird.
#[derive(Clone)]
pub struct TrustedKey {
    pub id: String,
    pub label: String,
    /// Fest ins Programm eingebaut (nicht entfernbar).
    pub builtin: bool,
    key: VerifyingKey,
}

impl std::fmt::Debug for TrustedKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TrustedKey").field("id", &self.id).field("label", &self.label).field("builtin", &self.builtin).finish()
    }
}

impl TrustedKey {
    pub fn new(label: impl Into<String>, key: VerifyingKey, builtin: bool) -> Self {
        TrustedKey { id: key_id(&key), label: label.into(), builtin, key }
    }

    /// Öffentlicher Schlüssel als Base64 (zum Weitergeben).
    pub fn public_b64(&self) -> String {
        encode_public(&self.key)
    }
}

/// Kurze, stabile Kennung eines öffentlichen Schlüssels: die ersten 8 Bytes von SHA-256, hex.
pub fn key_id(key: &VerifyingKey) -> String {
    hashing::to_hex(&hashing::sha256(key.as_bytes())[..8])
}

/// `a1b2-c3d4-e5f6-0718` – gut lesbar beim Vergleichen.
pub fn pretty_key_id(id: &str) -> String {
    id.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join("-")
}

pub fn encode_public(key: &VerifyingKey) -> String {
    b64::encode(key.as_bytes())
}

/// Öffentlicher Schlüssel als Base64 (44 Zeichen) oder Hex (64 Zeichen).
pub fn parse_public_key(text: &str) -> UpdateResult<VerifyingKey> {
    let bytes = parse_key_bytes(text)
        .ok_or_else(|| UpdateError::Other("Ungültiger Schlüssel: erwartet werden 32 Bytes als Base64 (44 Zeichen) oder Hex (64 Zeichen)".into()))?;
    let key = VerifyingKey::from_bytes(&bytes).map_err(|_| UpdateError::Other("Ungültiger Schlüssel: kein gültiger Ed25519-Punkt".into()))?;
    if key.is_weak() {
        return Err(UpdateError::Other("Unsicherer Schlüssel (Punkt kleiner Ordnung) abgelehnt".into()));
    }
    Ok(key)
}

fn parse_key_bytes(text: &str) -> Option<[u8; 32]> {
    let t = text.trim();
    let bytes = if t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit()) { hashing::from_hex(t)? } else { b64::decode_strict(t)? };
    bytes.try_into().ok()
}

/// Erzeugt einen neuen Signierschlüssel aus dem Zufallsgenerator des Betriebssystems.
pub fn generate_signing_key() -> UpdateResult<SigningKey> {
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).map_err(|e| UpdateError::Other(format!("Zufallszahlen nicht verfügbar: {e}")))?;
    Ok(SigningKey::from_bytes(&seed))
}

/// Liest einen geheimen Schlüssel: Base64 oder Hex, Kommentarzeilen mit `#` und Leerzeilen werden
/// ignoriert.
pub fn parse_secret_key(text: &str) -> UpdateResult<SigningKey> {
    let line = text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#')).unwrap_or("");
    let bytes =
        parse_key_bytes(line).ok_or_else(|| UpdateError::Other("Ungültiger geheimer Schlüssel (32 Bytes als Base64 oder Hex erwartet)".into()))?;
    Ok(SigningKey::from_bytes(&bytes))
}

pub fn read_secret_key_file(path: &Path) -> UpdateResult<SigningKey> {
    let text = std::fs::read_to_string(path).map_err(|e| UpdateError::io(path, e))?;
    parse_secret_key(&text)
}

/// Schreibt die Schlüsseldatei (nur für den Besitzer lesbar) und überschreibt nie eine vorhandene.
pub fn write_secret_key_file(path: &Path, key: &SigningKey) -> UpdateResult<()> {
    use std::io::Write;
    let public = key.verifying_key();
    let text = format!(
        "# Sentinel-Signaturschlüssel – GEHEIM. Nie weitergeben, nie ins Repository einchecken.\n# Öffentlicher Schlüssel: {}\n# Schlüssel-ID: {}\n{}\n",
        encode_public(&public),
        pretty_key_id(&key_id(&public)),
        b64::encode(&key.to_bytes())
    );
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path).map_err(|e| UpdateError::io(path, e))?;
    file.write_all(text.as_bytes()).map_err(|e| UpdateError::io(path, e))
}

/// Signiert die exakten Bytes von `manifest.json`.
pub fn sign_manifest(key: &SigningKey, manifest: &[u8]) -> SignatureFile {
    let signature: Signature = key.sign(&signed_message(manifest));
    SignatureFile {
        format: SIGNATURE_FORMAT.to_string(),
        algorithm: ALGORITHM.to_string(),
        key_id: key_id(&key.verifying_key()),
        signature: b64::encode(&signature.to_bytes()),
    }
}

fn signed_message(manifest: &[u8]) -> Vec<u8> {
    let mut msg = Vec::with_capacity(SIGN_CONTEXT.len() + manifest.len());
    msg.extend_from_slice(SIGN_CONTEXT);
    msg.extend_from_slice(manifest);
    msg
}

/// Prüft `manifest.sig` gegen `manifest.json`. Erst nach Erfolg darf das Manifest ausgewertet werden.
/// Liefert den Schlüssel, mit dem die Signatur gültig ist.
pub fn verify_manifest<'a>(trust: &'a TrustStore, manifest: &[u8], sig_bytes: &[u8]) -> UpdateResult<&'a TrustedKey> {
    if trust.is_empty() {
        return Err(UpdateError::NoTrustedKeys);
    }
    if sig_bytes.len() > MAX_SIGNATURE_FILE {
        return Err(UpdateError::BadSignature("Signaturdatei ist zu groß".into()));
    }
    let file: SignatureFile = serde_json::from_slice(sig_bytes).map_err(|e| UpdateError::BadSignature(format!("Signaturdatei nicht lesbar: {e}")))?;
    if file.format != SIGNATURE_FORMAT || file.algorithm != ALGORITHM {
        return Err(UpdateError::BadSignature(format!("unbekanntes Format „{}/{}“", file.format, file.algorithm)));
    }
    let key = trust.find(&file.key_id).ok_or_else(|| UpdateError::UnknownKey(pretty_key_id(&file.key_id)))?;
    let raw = b64::decode_strict(&file.signature).ok_or_else(|| UpdateError::BadSignature("Signatur ist kein gültiges Base64".into()))?;
    let signature = Signature::from_slice(&raw).map_err(|_| UpdateError::BadSignature("Signatur hat die falsche Länge".into()))?;
    key.key.verify_strict(&signed_message(manifest), &signature).map_err(|_| {
        UpdateError::BadSignature("Die Signatur stimmt nicht mit dem Manifest überein – das Paket wurde verändert oder ist nicht echt".into())
    })?;
    Ok(key)
}

#[derive(Serialize, Deserialize)]
struct KeyEntry {
    #[serde(default)]
    label: String,
    key: String,
}

/// Alle Schlüssel, denen Updates vertraut wird.
#[derive(Debug, Clone, Default)]
pub struct TrustStore {
    keys: Vec<TrustedKey>,
    /// Probleme beim Laden (defekte Einträge); nicht fatal.
    pub warnings: Vec<String>,
}

impl TrustStore {
    pub fn empty() -> Self {
        TrustStore::default()
    }

    pub fn from_keys(keys: Vec<TrustedKey>) -> Self {
        TrustStore { keys, warnings: Vec::new() }
    }

    /// Nur die ins Programm eingebauten Schlüssel.
    pub fn embedded() -> Self {
        let mut store = TrustStore::empty();
        store.add_entries(EMBEDDED_KEYS, true, "eingebaut");
        store
    }

    /// Eingebaute Schlüssel plus die des Anwenders.
    pub fn load(paths: &DataPaths) -> Self {
        let mut store = TrustStore::embedded();
        let file = paths.trusted_keys_file();
        if let Ok(text) = std::fs::read_to_string(&file) {
            store.add_entries(&text, false, "trusted_keys.json");
        }
        store
    }

    fn add_entries(&mut self, json: &str, builtin: bool, source: &str) {
        let entries: Vec<KeyEntry> = match serde_json::from_str(json) {
            Ok(v) => v,
            Err(e) => {
                self.warnings.push(format!("{source}: {e}"));
                return;
            }
        };
        for entry in entries {
            match parse_public_key(&entry.key) {
                Ok(key) => {
                    let label = if entry.label.trim().is_empty() { "Schlüssel".to_string() } else { entry.label.trim().to_string() };
                    let trusted = TrustedKey::new(label, key, builtin);
                    if self.find(&trusted.id).is_none() {
                        self.keys.push(trusted);
                    }
                }
                Err(e) => self.warnings.push(format!("{source}: {e}")),
            }
        }
    }

    pub fn keys(&self) -> &[TrustedKey] {
        &self.keys
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    pub fn find(&self, id: &str) -> Option<&TrustedKey> {
        let id = id.trim().replace('-', "").to_ascii_lowercase();
        self.keys.iter().find(|k| k.id == id)
    }
}

fn read_user_entries(path: &Path) -> Vec<KeyEntry> {
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn write_user_entries(path: &Path, entries: &[KeyEntry]) -> UpdateResult<()> {
    let json = serde_json::to_vec_pretty(entries)?;
    write_atomic(path, &json).map_err(|e| UpdateError::io(path, e))
}

/// Fügt einen öffentlichen Schlüssel zur Vertrauensliste des Anwenders hinzu.
pub fn add_user_key(paths: &DataPaths, key_text: &str, label: &str) -> UpdateResult<TrustedKey> {
    let key = parse_public_key(key_text)?;
    let trusted = TrustedKey::new(if label.trim().is_empty() { "Eigener Schlüssel" } else { label.trim() }, key, false);
    if TrustStore::load(paths).find(&trusted.id).is_some() {
        return Err(UpdateError::Other(format!("Dieser Schlüssel ({}) ist bereits eingerichtet", pretty_key_id(&trusted.id))));
    }
    let file = paths.trusted_keys_file();
    let mut entries = read_user_entries(&file);
    entries.push(KeyEntry { label: trusted.label.clone(), key: trusted.public_b64() });
    write_user_entries(&file, &entries)?;
    Ok(trusted)
}

/// Entfernt einen vom Anwender hinzugefügten Schlüssel. Eingebaute Schlüssel bleiben.
pub fn remove_user_key(paths: &DataPaths, id: &str) -> UpdateResult<bool> {
    let store = TrustStore::load(paths);
    if let Some(k) = store.find(id)
        && k.builtin
    {
        return Err(UpdateError::Other("Eingebaute Schlüssel lassen sich nicht entfernen".into()));
    }
    let wanted = id.trim().replace('-', "").to_ascii_lowercase();
    let file = paths.trusted_keys_file();
    let entries = read_user_entries(&file);
    let before = entries.len();
    let kept: Vec<KeyEntry> = entries.into_iter().filter(|e| parse_public_key(&e.key).map(|k| key_id(&k) != wanted).unwrap_or(true)).collect();
    if kept.len() == before {
        return Ok(false);
    }
    write_user_entries(&file, &kept)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keypair() -> (SigningKey, TrustStore) {
        let sk = generate_signing_key().unwrap();
        let store = TrustStore::from_keys(vec![TrustedKey::new("Test", sk.verifying_key(), false)]);
        (sk, store)
    }

    #[test]
    fn sign_and_verify_roundtrip() {
        let (sk, trust) = keypair();
        let manifest = br#"{"format":1}"#;
        let sig = serde_json::to_vec(&sign_manifest(&sk, manifest)).unwrap();
        let key = verify_manifest(&trust, manifest, &sig).unwrap();
        assert_eq!(key.label, "Test");
        assert_eq!(key.id, key_id(&sk.verifying_key()));
    }

    #[test]
    fn tampering_is_detected() {
        let (sk, trust) = keypair();
        let sig = serde_json::to_vec(&sign_manifest(&sk, b"original")).unwrap();
        assert!(matches!(verify_manifest(&trust, b"veraendert", &sig), Err(UpdateError::BadSignature(_))));
        // ein einzelnes Bit in der Signatur
        let mut file: SignatureFile = serde_json::from_slice(&sig).unwrap();
        let mut raw = b64::decode(&file.signature).unwrap();
        raw[10] ^= 1;
        file.signature = b64::encode(&raw);
        assert!(matches!(verify_manifest(&trust, b"original", &serde_json::to_vec(&file).unwrap()), Err(UpdateError::BadSignature(_))));
    }

    #[test]
    fn foreign_and_forged_keys_are_rejected() {
        let (sk_a, trust_a) = keypair();
        let (sk_b, _) = keypair();
        // Schlüssel B ist nicht in der Vertrauensliste
        let sig_b = serde_json::to_vec(&sign_manifest(&sk_b, b"m")).unwrap();
        assert!(matches!(verify_manifest(&trust_a, b"m", &sig_b), Err(UpdateError::UnknownKey(_))));
        // B gibt sich als A aus (key_id von A, Signatur von B)
        let mut forged = sign_manifest(&sk_b, b"m");
        forged.key_id = key_id(&sk_a.verifying_key());
        assert!(matches!(verify_manifest(&trust_a, b"m", &serde_json::to_vec(&forged).unwrap()), Err(UpdateError::BadSignature(_))));
        // leere Vertrauensliste
        assert!(matches!(verify_manifest(&TrustStore::empty(), b"m", &sig_b), Err(UpdateError::NoTrustedKeys)));
    }

    #[test]
    fn signature_is_bound_to_the_update_context() {
        // Eine Signatur über die rohen Bytes (ohne Domänentrenner) darf nicht gelten.
        let (sk, trust) = keypair();
        let raw: Signature = sk.sign(b"m");
        let file = SignatureFile {
            format: SIGNATURE_FORMAT.into(),
            algorithm: ALGORITHM.into(),
            key_id: key_id(&sk.verifying_key()),
            signature: b64::encode(&raw.to_bytes()),
        };
        assert!(verify_manifest(&trust, b"m", &serde_json::to_vec(&file).unwrap()).is_err());
    }

    #[test]
    fn malformed_signature_files() {
        let (sk, trust) = keypair();
        assert!(verify_manifest(&trust, b"m", b"{kaputt").is_err());
        assert!(verify_manifest(&trust, b"m", &vec![b' '; MAX_SIGNATURE_FILE + 1]).is_err());
        let mut good = sign_manifest(&sk, b"m");
        good.algorithm = "rsa".into();
        assert!(verify_manifest(&trust, b"m", &serde_json::to_vec(&good).unwrap()).is_err());
        let mut short = sign_manifest(&sk, b"m");
        short.signature = b64::encode(&[1, 2, 3]);
        assert!(verify_manifest(&trust, b"m", &serde_json::to_vec(&short).unwrap()).is_err());
    }

    #[test]
    fn key_parsing() {
        let (sk, _) = keypair();
        let public = sk.verifying_key();
        assert_eq!(parse_public_key(&encode_public(&public)).unwrap(), public);
        assert_eq!(parse_public_key(&hashing::to_hex(public.as_bytes())).unwrap(), public);
        assert!(parse_public_key("zu kurz").is_err());
        assert!(parse_public_key("").is_err());
        // der neutrale Punkt (kleine Ordnung) ist unsicher
        let mut identity = [0u8; 32];
        identity[0] = 1;
        assert!(parse_public_key(&b64::encode(&identity)).is_err());
        // Pretty-ID
        assert_eq!(pretty_key_id("0123456789abcdef"), "0123-4567-89ab-cdef");
    }

    #[test]
    fn secret_key_file_roundtrip_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("signing.key");
        let sk = generate_signing_key().unwrap();
        write_secret_key_file(&path, &sk).unwrap();
        assert_eq!(read_secret_key_file(&path).unwrap().to_bytes(), sk.to_bytes());
        assert!(write_secret_key_file(&path, &generate_signing_key().unwrap()).is_err(), "darf nicht überschreiben");
        assert_eq!(read_secret_key_file(&path).unwrap().to_bytes(), sk.to_bytes());
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("GEHEIM") && text.contains(&encode_public(&sk.verifying_key())));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        }
    }

    #[test]
    fn user_trust_list_add_remove_persist() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path());
        assert!(TrustStore::load(&paths).is_empty(), "ohne Schlüssel sind Updates aus");
        let sk = generate_signing_key().unwrap();
        let added = add_user_key(&paths, &encode_public(&sk.verifying_key()), "Mein Feed").unwrap();
        let store = TrustStore::load(&paths);
        assert_eq!(store.keys().len(), 1);
        assert_eq!(store.find(&pretty_key_id(&added.id)).unwrap().label, "Mein Feed");
        assert!(add_user_key(&paths, &encode_public(&sk.verifying_key()), "doppelt").is_err());
        assert!(add_user_key(&paths, "müll", "x").is_err());
        assert!(remove_user_key(&paths, &added.id).unwrap());
        assert!(!remove_user_key(&paths, &added.id).unwrap());
        assert!(TrustStore::load(&paths).is_empty());
    }

    #[test]
    fn embedded_trust_list_parses() {
        let store = TrustStore::embedded();
        assert!(store.warnings.is_empty(), "{:?}", store.warnings);
    }
}
