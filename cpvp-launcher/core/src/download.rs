//! Parallel downloads where every file is checked against its published size and hash before it is used.
//!
//! Files are written to a temporary name and only renamed into place once the hash matched, so a crash or a
//! broken connection never leaves a half-written file where the game would load it.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use futures::{StreamExt, TryStreamExt};
use tokio::io::AsyncWriteExt;

use crate::error::{coded, Error, Result};
use crate::fsutil::random_suffix;
use crate::hash::{Checksum, Hasher};
use crate::progress::{Cancel, Reporter};

/// How thoroughly a file that is already on disk is checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verify {
    /// Size and hash (libraries, game jar, Java).
    Hash,
    /// Size only: for content-addressed files (assets), whose name is their hash.
    Size,
}

#[derive(Clone, Debug)]
pub struct Download {
    pub url: String,
    pub path: PathBuf,
    /// Size of the final file, if known.
    pub size: Option<u64>,
    /// Hash of the final (decompressed) file, if known.
    pub checksum: Option<Checksum>,
    /// The URL serves LZMA-compressed data (Mojang's Java runtime).
    pub lzma: bool,
    /// Mark the file executable (Unix).
    pub executable: bool,
    pub verify: Verify,
}

impl Download {
    pub fn new(url: impl Into<String>, path: impl Into<PathBuf>) -> Self {
        Self {
            url: url.into(),
            path: path.into(),
            size: None,
            checksum: None,
            lzma: false,
            executable: false,
            verify: Verify::Hash,
        }
    }
    pub fn sha1(mut self, sha1: Option<&str>) -> Self {
        self.checksum = sha1.map(Checksum::sha1);
        self
    }
    pub fn checksum(mut self, checksum: Option<Checksum>) -> Self {
        self.checksum = checksum;
        self
    }
    pub fn size(mut self, size: Option<u64>) -> Self {
        self.size = size;
        self
    }
    pub fn verify(mut self, verify: Verify) -> Self {
        self.verify = verify;
        self
    }

    /// Whether the file on disk is already what we would download.
    pub fn is_present(&self) -> bool {
        let Ok(meta) = std::fs::metadata(&self.path) else { return false };
        if !meta.is_file() {
            return false;
        }
        if let Some(size) = self.size {
            if meta.len() != size {
                return false;
            }
        }
        match (&self.checksum, self.verify) {
            (Some(sum), Verify::Hash) => crate::hash::file_matches(&self.path, sum),
            _ => true,
        }
    }
}

/// Downloads everything that is missing or broken. Returns how many files were downloaded.
pub async fn download_all(
    http: &reqwest::Client,
    items: Vec<Download>,
    concurrency: usize,
    reporter: &Arc<Reporter>,
    cancel: &Cancel,
) -> Result<usize> {
    // 1. What is missing? Checking hashes is CPU work, so it runs on the blocking pool, in parallel.
    let checks = futures::stream::iter(
        items
            .into_iter()
            .map(|item| tokio::task::spawn_blocking(move || if item.is_present() { None } else { Some(item) })),
    )
    .buffer_unordered(num_threads() * 2)
    .try_collect::<Vec<_>>()
    .await
    .map_err(|e| coded("internal", e.to_string()))?;
    let missing: Vec<Download> = checks.into_iter().flatten().collect();
    if missing.is_empty() {
        return Ok(0);
    }
    cancel.check()?;

    let bytes_total: u64 = missing.iter().map(|d| d.size.unwrap_or(0)).sum();
    reporter.add_total(missing.len() as u64, bytes_total);
    let count = missing.len();

    // 2. Fetch them, many at a time.
    futures::stream::iter(missing.into_iter().map(|item| {
        let http = http.clone();
        let reporter = reporter.clone();
        let cancel = cancel.clone();
        async move {
            let mut attempt = 0;
            loop {
                attempt += 1;
                match fetch(&http, &item, &reporter, &cancel).await {
                    Ok(()) => break,
                    Err(Error::Cancelled) => return Err(Error::Cancelled),
                    Err(e) if attempt < 4 && is_retryable(&e) => {
                        log::warn!("download of {} failed (attempt {attempt}): {e}", item.url);
                        tokio::time::sleep(Duration::from_millis(400 * attempt)).await;
                    }
                    Err(e) => {
                        log::error!("download of {} failed: {e}", item.url);
                        return Err(e);
                    }
                }
            }
            reporter.item_done();
            Ok(())
        }
    }))
    .buffer_unordered(concurrency.max(1))
    .try_collect::<Vec<()>>()
    .await?;
    Ok(count)
}

fn is_retryable(e: &Error) -> bool {
    match e {
        Error::Http(e) => e.status().map(|s| s.is_server_error() || s.as_u16() == 429).unwrap_or(true),
        Error::Coded { code, .. } => *code == "download.mismatch",
        Error::Io(_) => true,
        _ => false,
    }
}

pub fn num_threads() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4)
}

async fn fetch(http: &reqwest::Client, item: &Download, reporter: &Reporter, cancel: &Cancel) -> Result<()> {
    cancel.check()?;
    let dir = item.path.parent().ok_or_else(|| coded("internal", "download target without folder"))?;
    tokio::fs::create_dir_all(dir).await?;
    let part = part_path(&item.path);
    let result = if item.lzma {
        fetch_lzma(http, item, &part, reporter, cancel).await
    } else {
        fetch_plain(http, item, &part, reporter, cancel).await
    };
    if let Err(e) = result {
        let _ = tokio::fs::remove_file(&part).await;
        return Err(e);
    }
    #[cfg(unix)]
    if item.executable {
        use std::os::unix::fs::PermissionsExt;
        tokio::fs::set_permissions(&part, std::fs::Permissions::from_mode(0o755)).await?;
    }
    if let Err(e) = tokio::fs::rename(&part, &item.path).await {
        let _ = tokio::fs::remove_file(&part).await;
        return Err(e.into());
    }
    Ok(())
}

fn part_path(path: &Path) -> PathBuf {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    path.with_file_name(format!(".{name}.{}.part", random_suffix()))
}

fn check(item: &Download, written: u64, hash: Option<String>) -> Result<()> {
    if let Some(size) = item.size {
        if written != size {
            return Err(coded("download.mismatch", format!("{}: expected {size} bytes, got {written}", item.url)));
        }
    }
    if let (Some(expected), Some(actual)) = (&item.checksum, hash) {
        if expected.hex != actual {
            return Err(coded("download.mismatch", format!("{}: checksum mismatch", item.url)));
        }
    }
    Ok(())
}

async fn fetch_plain(
    http: &reqwest::Client,
    item: &Download,
    part: &Path,
    reporter: &Reporter,
    cancel: &Cancel,
) -> Result<()> {
    let response = http.get(&item.url).send().await?.error_for_status()?;
    let mut file = tokio::fs::File::create(part).await?;
    let mut hasher = item.checksum.as_ref().map(|c| Hasher::new(c.kind));
    let mut written = 0u64;
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        cancel.check()?;
        let chunk = chunk?;
        if let Some(h) = hasher.as_mut() {
            h.update(&chunk);
        }
        file.write_all(&chunk).await?;
        written += chunk.len() as u64;
        reporter.add_bytes(chunk.len() as u64);
        if let Some(size) = item.size {
            if written > size {
                return Err(coded("download.mismatch", format!("{}: larger than announced", item.url)));
            }
        }
    }
    file.flush().await?;
    file.sync_all().await?;
    drop(file);
    check(item, written, hasher.map(Hasher::finish))
}

async fn fetch_lzma(
    http: &reqwest::Client,
    item: &Download,
    part: &Path,
    reporter: &Reporter,
    cancel: &Cancel,
) -> Result<()> {
    let response = http.get(&item.url).send().await?.error_for_status()?;
    let compressed = response.bytes().await?;
    cancel.check()?;
    let part = part.to_path_buf();
    let kind = item.checksum.as_ref().map(|c| c.kind);
    let (written, hash) = tokio::task::spawn_blocking(move || -> Result<(u64, Option<String>)> {
        let file = std::fs::File::create(&part)?;
        let mut writer =
            HashingWriter { inner: std::io::BufWriter::new(file), hasher: kind.map(Hasher::new), written: 0 };
        lzma_rs::lzma_decompress(&mut std::io::Cursor::new(&compressed[..]), &mut writer)
            .map_err(|e| coded("download.mismatch", format!("broken lzma data: {e}")))?;
        use std::io::Write;
        writer.inner.flush()?;
        writer.inner.get_ref().sync_all()?;
        Ok((writer.written, writer.hasher.map(Hasher::finish)))
    })
    .await
    .map_err(|e| coded("internal", e.to_string()))??;
    reporter.add_bytes(written);
    check(item, written, hash)
}

struct HashingWriter<W: std::io::Write> {
    inner: W,
    hasher: Option<Hasher>,
    written: u64,
}

impl<W: std::io::Write> std::io::Write for HashingWriter<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let n = self.inner.write(buf)?;
        if let Some(h) = self.hasher.as_mut() {
            h.update(&buf[..n]);
        }
        self.written += n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}
