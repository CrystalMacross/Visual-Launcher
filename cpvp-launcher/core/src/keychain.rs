//! Secrets (Microsoft refresh tokens, Minecraft session tokens) live in the operating system's keychain:
//! Windows Credential Manager, macOS Keychain, or the Secret Service (GNOME Keyring, KWallet) on Linux.
//! They are never written to the launcher's own files. Without a keychain, they are only kept in memory
//! and the user signs in again after a restart.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use zeroize::Zeroizing;

use crate::error::{coded, Result};

pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<Zeroizing<String>>>;
    fn set(&self, key: &str, value: &str) -> Result<()>;
    fn delete(&self, key: &str) -> Result<()>;
    /// Whether secrets survive a restart.
    fn persistent(&self) -> bool;
}

/// Windows limits a credential to 2560 bytes (1280 UTF-16 characters); tokens can be longer, so they are split.
const CHUNK: usize = 1000;
const CHUNK_HEADER: &str = "cpvp-chunks:";

/// The OS keychain, behind a minimal key/value interface.
pub trait RawStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>>;
    fn set(&self, key: &str, value: &str) -> Result<()>;
    fn delete(&self, key: &str) -> Result<()>;
}

struct Keyring {
    service: String,
}

fn keyring_error(e: keyring::Error) -> crate::Error {
    coded("keychain.failed", e.to_string())
}

impl RawStore for Keyring {
    fn get(&self, key: &str) -> Result<Option<String>> {
        let entry = keyring::Entry::new(&self.service, key).map_err(keyring_error)?;
        match entry.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(keyring_error(e)),
        }
    }
    fn set(&self, key: &str, value: &str) -> Result<()> {
        keyring::Entry::new(&self.service, key).and_then(|e| e.set_password(value)).map_err(keyring_error)
    }
    fn delete(&self, key: &str) -> Result<()> {
        match keyring::Entry::new(&self.service, key).and_then(|e| e.delete_credential()) {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(keyring_error(e)),
        }
    }
}

/// Splits long values over several entries.
pub struct Chunked<S: RawStore> {
    raw: S,
}

impl<S: RawStore> Chunked<S> {
    pub fn new(raw: S) -> Self {
        Self { raw }
    }

    fn chunk_count(&self, key: &str) -> Result<Option<usize>> {
        Ok(self.raw.get(key)?.and_then(|head| head.strip_prefix(CHUNK_HEADER).and_then(|n| n.parse().ok())))
    }
}

impl<S: RawStore> SecretStore for Chunked<S> {
    fn get(&self, key: &str) -> Result<Option<Zeroizing<String>>> {
        let Some(head) = self.raw.get(key)?.map(Zeroizing::new) else { return Ok(None) };
        let Some(count) = head.strip_prefix(CHUNK_HEADER).and_then(|n| n.parse::<usize>().ok()) else {
            return Ok(Some(head));
        };
        let mut value = Zeroizing::new(String::new());
        for i in 0..count {
            match self.raw.get(&format!("{key}#{i}"))? {
                Some(part) => value.push_str(&Zeroizing::new(part)),
                None => return Ok(None),
            }
        }
        Ok(Some(value))
    }

    fn set(&self, key: &str, value: &str) -> Result<()> {
        self.delete(key)?;
        if value.len() <= CHUNK && !value.starts_with(CHUNK_HEADER) {
            return self.raw.set(key, value);
        }
        let chars: Vec<char> = value.chars().collect();
        let parts: Vec<String> = chars.chunks(CHUNK).map(|c| c.iter().collect()).collect();
        for (i, part) in parts.iter().enumerate() {
            self.raw.set(&format!("{key}#{i}"), &Zeroizing::new(part.clone()))?;
        }
        self.raw.set(key, &format!("{CHUNK_HEADER}{}", parts.len()))
    }

    fn delete(&self, key: &str) -> Result<()> {
        if let Some(count) = self.chunk_count(key)? {
            for i in 0..count {
                self.raw.delete(&format!("{key}#{i}"))?;
            }
        }
        self.raw.delete(key)
    }

    fn persistent(&self) -> bool {
        true
    }
}

/// Secrets for this session only.
#[derive(Default)]
pub struct MemoryStore {
    values: Mutex<HashMap<String, Zeroizing<String>>>,
}

impl SecretStore for MemoryStore {
    fn get(&self, key: &str) -> Result<Option<Zeroizing<String>>> {
        Ok(self.values.lock().unwrap().get(key).cloned())
    }
    fn set(&self, key: &str, value: &str) -> Result<()> {
        self.values.lock().unwrap().insert(key.to_owned(), Zeroizing::new(value.to_owned()));
        Ok(())
    }
    fn delete(&self, key: &str) -> Result<()> {
        self.values.lock().unwrap().remove(key);
        Ok(())
    }
    fn persistent(&self) -> bool {
        false
    }
}

/// The system keychain if it works (checked with a test entry), otherwise memory only.
pub fn open(service: &str) -> Arc<dyn SecretStore> {
    if std::env::var_os("CPVP_LAUNCHER_NO_KEYCHAIN").is_some() {
        return Arc::new(MemoryStore::default());
    }
    let service = service.to_owned();
    // A missing Secret Service can make D-Bus wait for a long time: give it five seconds.
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let store = Chunked::new(Keyring { service });
        let probe = format!("probe-{}", crate::fsutil::random_suffix());
        let works = store.raw.set(&probe, "ok").is_ok()
            && matches!(store.raw.get(&probe), Ok(Some(v)) if v == "ok")
            && store.raw.delete(&probe).is_ok();
        let _ = tx.send(works.then_some(store));
    });
    match rx.recv_timeout(Duration::from_secs(5)) {
        Ok(Some(store)) => Arc::new(store),
        _ => {
            log::warn!("no usable system keychain: sign-ins are kept in memory only");
            Arc::new(MemoryStore::default())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Behaves like Windows: values longer than 1280 characters are refused.
    #[derive(Default)]
    struct Small(Mutex<HashMap<String, String>>);

    impl RawStore for Small {
        fn get(&self, key: &str) -> Result<Option<String>> {
            Ok(self.0.lock().unwrap().get(key).cloned())
        }
        fn set(&self, key: &str, value: &str) -> Result<()> {
            if value.encode_utf16().count() > 1280 {
                return Err(coded("keychain.failed", "too long"));
            }
            self.0.lock().unwrap().insert(key.into(), value.into());
            Ok(())
        }
        fn delete(&self, key: &str) -> Result<()> {
            self.0.lock().unwrap().remove(key);
            Ok(())
        }
    }

    #[test]
    fn long_values_are_split() {
        let store = Chunked::new(Small::default());
        let long: String = (0..3500).map(|i| char::from(b'a' + (i % 26) as u8)).collect();
        store.set("token", &long).unwrap();
        assert_eq!(store.get("token").unwrap().unwrap().as_str(), long);
        assert_eq!(store.raw.0.lock().unwrap().len(), 5); // header + 4 parts
        store.set("token", "short").unwrap();
        assert_eq!(store.get("token").unwrap().unwrap().as_str(), "short");
        assert_eq!(store.raw.0.lock().unwrap().len(), 1);
        store.delete("token").unwrap();
        assert!(store.get("token").unwrap().is_none());
        assert!(store.raw.0.lock().unwrap().is_empty());
    }

    #[test]
    fn memory_store() {
        let store = MemoryStore::default();
        store.set("a", "b").unwrap();
        assert_eq!(store.get("a").unwrap().unwrap().as_str(), "b");
        assert!(!store.persistent());
    }
}
