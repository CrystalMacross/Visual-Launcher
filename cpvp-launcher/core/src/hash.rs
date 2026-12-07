//! SHA-1 / SHA-256 / SHA-512 of files and byte slices, as lowercase hex.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use sha1::Digest;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HashKind {
    Sha1,
    Sha256,
    Sha512,
}

/// An expected hash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checksum {
    pub kind: HashKind,
    pub hex: String,
}

impl Checksum {
    pub fn sha1(hex: impl Into<String>) -> Self {
        Self { kind: HashKind::Sha1, hex: hex.into().to_ascii_lowercase() }
    }
    pub fn sha512(hex: impl Into<String>) -> Self {
        Self { kind: HashKind::Sha512, hex: hex.into().to_ascii_lowercase() }
    }
    pub fn sha256(hex: impl Into<String>) -> Self {
        Self { kind: HashKind::Sha256, hex: hex.into().to_ascii_lowercase() }
    }
}

/// Incremental hasher for any of the kinds.
pub enum Hasher {
    Sha1(sha1::Sha1),
    Sha256(sha2::Sha256),
    Sha512(sha2::Sha512),
}

impl Hasher {
    pub fn new(kind: HashKind) -> Self {
        match kind {
            HashKind::Sha1 => Hasher::Sha1(sha1::Sha1::new()),
            HashKind::Sha256 => Hasher::Sha256(sha2::Sha256::new()),
            HashKind::Sha512 => Hasher::Sha512(sha2::Sha512::new()),
        }
    }
    pub fn update(&mut self, data: &[u8]) {
        match self {
            Hasher::Sha1(h) => h.update(data),
            Hasher::Sha256(h) => h.update(data),
            Hasher::Sha512(h) => h.update(data),
        }
    }
    pub fn finish(self) -> String {
        match self {
            Hasher::Sha1(h) => hex(&h.finalize()),
            Hasher::Sha256(h) => hex(&h.finalize()),
            Hasher::Sha512(h) => hex(&h.finalize()),
        }
    }
}

pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 15) as usize] as char);
    }
    out
}

pub fn bytes_hash(kind: HashKind, data: &[u8]) -> String {
    let mut h = Hasher::new(kind);
    h.update(data);
    h.finish()
}

pub fn sha1(data: &[u8]) -> String {
    bytes_hash(HashKind::Sha1, data)
}

/// Hashes a file (blocking; call from a blocking thread for big files).
pub fn file_hash(path: &Path, kind: HashKind) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut h = Hasher::new(kind);
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finish())
}

/// Whether `path` exists and has the expected hash.
pub fn file_matches(path: &Path, expected: &Checksum) -> bool {
    file_hash(path, expected.kind).map(|h| h == expected.hex).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_vectors() {
        assert_eq!(sha1(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(
            bytes_hash(HashKind::Sha256, b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(bytes_hash(HashKind::Sha512, b"abc").starts_with("ddaf35a193617aba"));
    }

    #[test]
    fn files() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("f");
        std::fs::write(&p, b"abc").unwrap();
        assert!(file_matches(&p, &Checksum::sha1("A9993E364706816ABA3E25717850C26C9CD0D89D")));
        assert!(!file_matches(&p, &Checksum::sha1("00")));
        assert!(!file_matches(&dir.path().join("missing"), &Checksum::sha1("00")));
    }
}
