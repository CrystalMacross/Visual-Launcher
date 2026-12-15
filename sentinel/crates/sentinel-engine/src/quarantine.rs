//! Quarantäne: Dateien werden mit XChaCha20-Poly1305 verschlüsselt abgelegt.
//!
//! Zweck der Verschlüsselung ist nicht Geheimhaltung, sondern Entschärfung: die isolierte
//! Datei ist weder ausführbar noch für andere Scanner als Schadcode erkennbar. Der Schlüssel
//! liegt neben den Daten (`.key`).
//!
//! Format: `SQF1` | 16 Byte Nonce-Präfix | Chunks zu je 1 MiB Klartext (+16 Byte Tag).
//! Nonce je Chunk = Präfix ‖ Zähler (u64, BE); das AAD-Byte markiert den letzten Chunk
//! (verhindert Abschneiden und Umsortieren).

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chacha20poly1305::aead::{Aead, Payload};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::journal::now_ts;
use crate::paths::write_atomic;
use crate::types::{Category, Detection, Verdict};

const MAGIC: &[u8; 4] = b"SQF1";
const CHUNK: usize = 1024 * 1024;
const TAG: usize = 16;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuarantineItem {
    pub id: String,
    pub original_path: PathBuf,
    pub detection_name: String,
    pub category: Category,
    pub verdict: Verdict,
    pub sha256: String,
    pub size: u64,
    pub quarantined_at: i64,
}

pub struct Quarantine {
    dir: PathBuf,
    key: [u8; 32],
    lock: Mutex<()>,
}

fn qerr(msg: impl Into<String>) -> Error {
    Error::Quarantine(msg.into())
}

fn random_bytes<const N: usize>() -> Result<[u8; N]> {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).map_err(|e| qerr(format!("Zufallszahlen nicht verfügbar: {e}")))?;
    Ok(b)
}

fn nonce_for(prefix: &[u8; 16], counter: u64) -> Result<XNonce> {
    let mut n = [0u8; 24];
    n[..16].copy_from_slice(prefix);
    n[16..].copy_from_slice(&counter.to_be_bytes());
    XNonce::try_from(&n[..]).map_err(|_| qerr("Nonce ungültig"))
}

impl Quarantine {
    pub fn open(dir: impl Into<PathBuf>) -> Result<Quarantine> {
        let dir = dir.into();
        std::fs::create_dir_all(&dir).map_err(|e| Error::io(&dir, e))?;
        let key_path = dir.join(".key");
        let key: [u8; 32] = match std::fs::read(&key_path) {
            Ok(b) if b.len() == 32 => b.try_into().expect("Länge geprüft"),
            _ => {
                let k = random_bytes::<32>()?;
                std::fs::write(&key_path, k).map_err(|e| Error::io(&key_path, e))?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600));
                }
                k
            }
        };
        Ok(Quarantine { dir, key, lock: Mutex::new(()) })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn cipher(&self) -> Result<XChaCha20Poly1305> {
        XChaCha20Poly1305::new_from_slice(&self.key).map_err(|_| qerr("Schlüssel ungültig"))
    }

    fn index_path(&self) -> PathBuf {
        self.dir.join("index.json")
    }

    fn data_path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.sqf"))
    }

    fn read_index(&self) -> Vec<QuarantineItem> {
        std::fs::read(self.index_path()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    fn write_index(&self, items: &[QuarantineItem]) -> Result<()> {
        let json = serde_json::to_vec_pretty(items)?;
        write_atomic(&self.index_path(), &json).map_err(|e| Error::io(self.index_path(), e))
    }

    pub fn list(&self) -> Vec<QuarantineItem> {
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut items = self.read_index();
        items.sort_by_key(|i| std::cmp::Reverse(i.quarantined_at));
        items
    }

    /// Verschlüsselt `path` in die Quarantäne und löscht das Original.
    pub fn add(&self, path: &Path, detection: &Detection) -> Result<QuarantineItem> {
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let meta = std::fs::symlink_metadata(path).map_err(|e| Error::io(path, e))?;
        if !meta.is_file() {
            return Err(qerr("Nur reguläre Dateien können isoliert werden"));
        }
        let id = crate::hashing::to_hex(&random_bytes::<8>()?);
        let data_path = self.data_path(&id);
        let result = self.encrypt_file(path, &data_path, meta.len());
        if let Err(e) = result {
            let _ = std::fs::remove_file(&data_path);
            return Err(e);
        }
        if let Err(e) = std::fs::remove_file(path) {
            // Original nicht löschbar (z. B. in Benutzung) -> Quarantäne-Kopie wieder entfernen
            let _ = std::fs::remove_file(&data_path);
            return Err(Error::Quarantine(format!("Datei konnte nicht entfernt werden (in Benutzung?): {e}")));
        }
        let item = QuarantineItem {
            id,
            original_path: path.to_path_buf(),
            detection_name: detection.name.clone(),
            category: detection.category,
            verdict: detection.verdict,
            sha256: detection.sha256.clone(),
            size: meta.len(),
            quarantined_at: now_ts(),
        };
        let mut items = self.read_index();
        items.push(item.clone());
        self.write_index(&items)?;
        Ok(item)
    }

    fn encrypt_file(&self, src: &Path, dest: &Path, expected_len: u64) -> Result<()> {
        let cipher = self.cipher()?;
        let prefix = random_bytes::<16>()?;
        let mut input = std::fs::File::open(src).map_err(|e| Error::io(src, e))?;
        let mut out = std::fs::File::create(dest).map_err(|e| Error::io(dest, e))?;
        out.write_all(MAGIC).map_err(|e| Error::io(dest, e))?;
        out.write_all(&prefix).map_err(|e| Error::io(dest, e))?;

        let chunks = expected_len.div_ceil(CHUNK as u64).max(1);
        let mut buf = vec![0u8; CHUNK];
        let mut total = 0u64;
        for i in 0..chunks {
            let want = if i + 1 == chunks { (expected_len - i * CHUNK as u64) as usize } else { CHUNK };
            input.read_exact(&mut buf[..want]).map_err(|_| qerr("Datei hat sich während der Isolierung verändert"))?;
            total += want as u64;
            let last = u8::from(i + 1 == chunks);
            let ct = cipher
                .encrypt(&nonce_for(&prefix, i)?, Payload { msg: &buf[..want], aad: &[last] })
                .map_err(|_| qerr("Verschlüsselung fehlgeschlagen"))?;
            out.write_all(&ct).map_err(|e| Error::io(dest, e))?;
        }
        let mut probe = [0u8; 1];
        if input.read(&mut probe).map_err(|e| Error::io(src, e))? != 0 {
            return Err(qerr("Datei ist während der Isolierung gewachsen"));
        }
        debug_assert_eq!(total, expected_len);
        out.sync_all().map_err(|e| Error::io(dest, e))
    }

    fn decrypt_to(&self, id: &str, dest: &Path) -> Result<()> {
        let cipher = self.cipher()?;
        let src = self.data_path(id);
        let bytes = std::fs::read(&src).map_err(|e| Error::io(&src, e))?;
        if bytes.len() < 20 + TAG || &bytes[..4] != MAGIC {
            return Err(qerr("Quarantäne-Datei ist beschädigt"));
        }
        let prefix: [u8; 16] = bytes[4..20].try_into().expect("Länge geprüft");
        let body = &bytes[20..];
        let stride = CHUNK + TAG;
        let chunks = body.len().div_ceil(stride).max(1);

        let tmp = dest.with_extension("sentinel-restore");
        let mut out = std::fs::File::create(&tmp).map_err(|e| Error::io(&tmp, e))?;
        for i in 0..chunks {
            let part = &body[i * stride..((i + 1) * stride).min(body.len())];
            let last = u8::from(i + 1 == chunks);
            let pt = cipher.decrypt(&nonce_for(&prefix, i as u64)?, Payload { msg: part, aad: &[last] }).map_err(|_| {
                let _ = std::fs::remove_file(&tmp);
                qerr("Entschlüsselung fehlgeschlagen – die Datei wurde verändert oder ist beschädigt")
            })?;
            out.write_all(&pt).map_err(|e| Error::io(&tmp, e))?;
        }
        out.sync_all().map_err(|e| Error::io(&tmp, e))?;
        drop(out);
        std::fs::rename(&tmp, dest).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            Error::io(dest, e)
        })
    }

    /// Stellt eine Datei wieder her (Standard: an den ursprünglichen Ort). Überschreibt nie.
    pub fn restore(&self, id: &str, dest: Option<&Path>) -> Result<PathBuf> {
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut items = self.read_index();
        let pos = items.iter().position(|i| i.id == id).ok_or_else(|| qerr("Eintrag nicht gefunden"))?;
        let target = dest.map(Path::to_path_buf).unwrap_or_else(|| items[pos].original_path.clone());
        if target.exists() {
            return Err(qerr(format!("Zieldatei existiert bereits: {}", target.display())));
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
        }
        self.decrypt_to(id, &target)?;
        let _ = std::fs::remove_file(self.data_path(id));
        items.remove(pos);
        self.write_index(&items)?;
        Ok(target)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut items = self.read_index();
        let pos = items.iter().position(|i| i.id == id).ok_or_else(|| qerr("Eintrag nicht gefunden"))?;
        let _ = std::fs::remove_file(self.data_path(id));
        items.remove(pos);
        self.write_index(&items)
    }

    /// Löscht alle Einträge endgültig; gibt die Anzahl zurück.
    pub fn clear(&self) -> Result<usize> {
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let items = self.read_index();
        for i in &items {
            let _ = std::fs::remove_file(self.data_path(&i.id));
        }
        self.write_index(&[])?;
        Ok(items.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::DetectionSource;

    fn det(path: &Path) -> Detection {
        Detection {
            path: path.to_path_buf(),
            inner_path: None,
            name: "Test.Det".into(),
            category: Category::Test,
            verdict: Verdict::Malicious,
            source: DetectionSource::Signature,
            score: 0,
            reasons: vec![],
            sha256: "00".into(),
            size: 0,
        }
    }

    #[test]
    fn roundtrip_various_sizes() {
        let dir = tempfile::tempdir().unwrap();
        let q = Quarantine::open(dir.path().join("q")).unwrap();
        for size in [0usize, 1, 100, CHUNK - 1, CHUNK, CHUNK + 1, 3 * CHUNK + 17] {
            let f = dir.path().join(format!("f{size}.bin"));
            let data: Vec<u8> = (0..size).map(|i| (i * 31 % 251) as u8).collect();
            std::fs::write(&f, &data).unwrap();
            let item = q.add(&f, &det(&f)).unwrap();
            assert!(!f.exists(), "Original muss entfernt sein");
            // gespeicherte Datei darf den Klartext nicht enthalten
            let stored = std::fs::read(q.data_path(&item.id)).unwrap();
            if size >= 100 {
                assert!(!stored.windows(64).any(|w| w == &data[..64]));
            }
            let restored = q.restore(&item.id, None).unwrap();
            assert_eq!(std::fs::read(restored).unwrap(), data, "Größe {size}");
        }
        assert!(q.list().is_empty());
    }

    #[test]
    fn restore_never_overwrites_and_can_redirect() {
        let dir = tempfile::tempdir().unwrap();
        let q = Quarantine::open(dir.path().join("q")).unwrap();
        let f = dir.path().join("a.txt");
        std::fs::write(&f, b"original").unwrap();
        let item = q.add(&f, &det(&f)).unwrap();
        std::fs::write(&f, b"neue datei").unwrap();
        assert!(q.restore(&item.id, None).is_err());
        assert_eq!(std::fs::read(&f).unwrap(), b"neue datei");
        let other = dir.path().join("sub/b.txt");
        q.restore(&item.id, Some(&other)).unwrap();
        assert_eq!(std::fs::read(other).unwrap(), b"original");
    }

    #[test]
    fn tampering_is_detected() {
        let dir = tempfile::tempdir().unwrap();
        let q = Quarantine::open(dir.path().join("q")).unwrap();
        let f = dir.path().join("a.bin");
        std::fs::write(&f, vec![7u8; 3 * CHUNK]).unwrap();
        let item = q.add(&f, &det(&f)).unwrap();
        let p = q.data_path(&item.id);
        let mut stored = std::fs::read(&p).unwrap();
        let n = stored.len();
        stored[n / 2] ^= 1;
        std::fs::write(&p, &stored).unwrap();
        assert!(q.restore(&item.id, None).is_err());
        assert!(!f.exists());
        // abgeschnitten (letzter Chunk fehlt)
        let mut stored = std::fs::read(&p).unwrap();
        stored[n / 2] ^= 1;
        stored.truncate(20 + 2 * (CHUNK + TAG));
        std::fs::write(&p, &stored).unwrap();
        assert!(q.restore(&item.id, None).is_err());
    }

    #[test]
    fn delete_clear_and_persistence() {
        let dir = tempfile::tempdir().unwrap();
        let qdir = dir.path().join("q");
        let ids: Vec<String> = {
            let q = Quarantine::open(&qdir).unwrap();
            (0..3)
                .map(|i| {
                    let f = dir.path().join(format!("{i}.txt"));
                    std::fs::write(&f, format!("inhalt {i}")).unwrap();
                    q.add(&f, &det(&f)).unwrap().id
                })
                .collect()
        };
        // neu öffnen: Schlüssel und Index bleiben erhalten
        let q = Quarantine::open(&qdir).unwrap();
        assert_eq!(q.list().len(), 3);
        q.delete(&ids[0]).unwrap();
        assert!(q.delete(&ids[0]).is_err());
        let restored = q.restore(&ids[1], None).unwrap();
        assert_eq!(std::fs::read_to_string(restored).unwrap(), "inhalt 1");
        assert_eq!(q.clear().unwrap(), 1);
        assert!(q.list().is_empty());
    }
}
