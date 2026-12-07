//! The Java runtime: Mojang publishes one per Minecraft generation and platform, so nobody has to install Java.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::download::{download_all, Download};
use crate::error::{coded, Result};
use crate::hash::Checksum;
use crate::progress::{Cancel, Reporter, Stage};
use crate::{fsutil, hash, http, Ctx, Paths};

pub const RUNTIME_INDEX_URL: &str =
    "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

/// Mojang's name for this platform in the runtime index.
pub fn platform() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Some("windows-x64"),
        ("windows", "aarch64") => Some("windows-arm64"),
        ("windows", "x86") => Some("windows-x86"),
        ("macos", "x86_64") => Some("mac-os"),
        ("macos", "aarch64") => Some("mac-os-arm64"),
        ("linux", "x86_64") => Some("linux"),
        ("linux", "x86") => Some("linux-i386"),
        _ => None,
    }
}

#[derive(Deserialize)]
struct RuntimeEntry {
    manifest: Blob,
    version: RuntimeVersion,
}

#[derive(Deserialize)]
struct RuntimeVersion {
    name: String,
}

#[derive(Deserialize)]
struct Blob {
    sha1: String,
    size: u64,
    url: String,
}

#[derive(Deserialize)]
struct RuntimeManifest {
    files: BTreeMap<String, RuntimeFile>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum RuntimeFile {
    Directory,
    File {
        #[serde(default)]
        executable: bool,
        downloads: FileDownloads,
    },
    Link {
        target: String,
    },
}

#[derive(Deserialize)]
struct FileDownloads {
    raw: Blob,
    #[serde(default)]
    lzma: Option<Blob>,
}

/// A Java installation the game can run on.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct JavaInstall {
    /// `javaw.exe` on Windows (no console window), `java` elsewhere.
    pub java: PathBuf,
    pub major: u32,
    pub version: String,
}

#[derive(Serialize, Deserialize)]
struct Marker {
    version: String,
    manifest_sha1: String,
    platform: String,
}

pub fn runtime_dir(paths: &Paths, component: &str) -> PathBuf {
    paths.runtimes().join(fsutil::safe_file_name(component))
}

fn marker_path(paths: &Paths, component: &str) -> PathBuf {
    paths.runtimes().join(format!("{}.json", fsutil::safe_file_name(component)))
}

/// The executable inside a Java home.
pub fn java_binary(home: &Path) -> Option<PathBuf> {
    let candidates: &[&str] = if cfg!(windows) {
        &["bin/javaw.exe", "bin/java.exe"]
    } else if cfg!(target_os = "macos") {
        &["jre.bundle/Contents/Home/bin/java", "Contents/Home/bin/java", "bin/java"]
    } else {
        &["bin/java"]
    };
    candidates.iter().map(|c| home.join(c)).find(|p| p.is_file())
}

/// The major version from a Java home's `release` file (`JAVA_VERSION="21.0.5"` or `"1.8.0_51"`).
pub fn read_major(home: &Path) -> Option<u32> {
    let text = std::fs::read_to_string(home.join("release")).ok()?;
    let line = text.lines().find(|l| l.starts_with("JAVA_VERSION="))?;
    let version = line.trim_start_matches("JAVA_VERSION=").trim_matches('"');
    parse_major(version)
}

pub fn parse_major(version: &str) -> Option<u32> {
    let mut parts = version.split(['.', '_', '-', '+']);
    let first: u32 = parts.next()?.parse().ok()?;
    if first == 1 {
        parts.next()?.parse().ok()
    } else {
        Some(first)
    }
}

/// The Java home of a `bin/java` executable.
pub fn home_of(binary: &Path) -> Option<PathBuf> {
    binary.parent()?.parent().map(Path::to_path_buf)
}

/// A runtime that is fully installed (no network needed).
pub fn installed(paths: &Paths, component: &str, fallback_major: u32) -> Option<JavaInstall> {
    let marker: Marker = fsutil::read_json(&marker_path(paths, component)).ok().flatten()?;
    let java = java_binary(&runtime_dir(paths, component))?;
    let major = home_of(&java).and_then(|h| read_major(&h)).unwrap_or(fallback_major);
    Some(JavaInstall { java, major, version: marker.version })
}

/// Makes sure the newest runtime `component` is installed; works offline if one is already there.
pub async fn ensure(
    ctx: &Ctx,
    component: &str,
    fallback_major: u32,
    reporter: &Arc<Reporter>,
    cancel: &Cancel,
) -> Result<JavaInstall> {
    let platform = platform().ok_or_else(|| coded("java.unsupported", "Mojang offers no Java for this system"))?;
    let index_cache = ctx.paths.meta().join("java-runtimes.json");
    let index =
        match http::cached_bytes(&ctx.http, RUNTIME_INDEX_URL, &index_cache, Duration::from_secs(6 * 3600)).await {
            Ok(bytes) => bytes,
            Err(e) => return installed(&ctx.paths, component, fallback_major).ok_or(e),
        };
    let index: BTreeMap<String, BTreeMap<String, Vec<RuntimeEntry>>> = serde_json::from_slice(&index)?;
    let entry = index
        .get(platform)
        .and_then(|p| p.get(component))
        .and_then(|v| v.first())
        .ok_or_else(|| coded("java.unavailable", format!("no {component} for {platform}")))?;

    let marker: Option<Marker> = fsutil::read_json(&marker_path(&ctx.paths, component)).ok().flatten();
    if marker.as_ref().is_some_and(|m| m.manifest_sha1 == entry.manifest.sha1) {
        if let Some(install) = installed(&ctx.paths, component, fallback_major) {
            return Ok(install);
        }
    }

    log::info!("installing Java runtime {component} {} for {platform}", entry.version.name);
    let bytes = http::get_bytes(&ctx.http, &entry.manifest.url).await?;
    if bytes.len() as u64 != entry.manifest.size || hash::sha1(&bytes) != entry.manifest.sha1 {
        return Err(coded("download.mismatch", "Java runtime manifest does not match its checksum"));
    }
    let manifest: RuntimeManifest = serde_json::from_slice(&bytes)?;
    let dir = runtime_dir(&ctx.paths, component);
    std::fs::create_dir_all(&dir)?;

    let mut downloads = Vec::new();
    let mut links = Vec::new();
    for (name, file) in &manifest.files {
        let safe =
            !name.is_empty() && !name.starts_with('/') && !name.contains('\\') && name.split('/').all(|p| p != "..");
        if !safe {
            return Err(coded("download.mismatch", format!("bad path in Java manifest: {name}")));
        }
        let path = dir.join(name);
        match file {
            RuntimeFile::Directory => std::fs::create_dir_all(&path)?,
            RuntimeFile::File { executable, downloads: d } => {
                let (url, lzma) = match &d.lzma {
                    Some(lzma) => (lzma.url.clone(), true),
                    None => (d.raw.url.clone(), false),
                };
                let mut download =
                    Download::new(url, path).size(Some(d.raw.size)).checksum(Some(Checksum::sha1(d.raw.sha1.clone())));
                download.lzma = lzma;
                download.executable = *executable;
                downloads.push(download);
            }
            RuntimeFile::Link { target } => links.push((path, target.clone())),
        }
    }
    reporter.stage(Stage::Java, 0, 0);
    download_all(&ctx.http, downloads, ctx.concurrency, reporter, cancel).await?;

    #[cfg(unix)]
    for (path, target) in links {
        if target.starts_with('/') {
            continue;
        }
        let _ = std::fs::remove_file(&path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::os::unix::fs::symlink(&target, &path)?;
    }
    #[cfg(not(unix))]
    for (path, target) in links {
        // Windows runtimes have no links worth keeping; copy the few there are.
        if let Some(source) = path.parent().map(|p| p.join(&target)) {
            if source.is_file() {
                let _ = std::fs::copy(source, &path);
            }
        }
    }

    fsutil::write_json(
        &marker_path(&ctx.paths, component),
        &Marker {
            version: entry.version.name.clone(),
            manifest_sha1: entry.manifest.sha1.clone(),
            platform: platform.into(),
        },
    )?;
    installed(&ctx.paths, component, fallback_major)
        .ok_or_else(|| coded("java.broken", "Java runtime incomplete after installing"))
}

/// Mojang's runtimes come without Java's default class data sharing archive. Creating it once (about two
/// seconds) lets every later JVM map the core classes instead of loading them.
///
/// (A dynamic archive of the game's own classes, `-XX:+AutoCreateSharedArchive`, was measured too: it saved
/// about a second per start but made the first start after every change half a minute slower.)
pub async fn ensure_cds_base(java: &JavaInstall) {
    if java.major < 12 {
        return;
    }
    let Some(home) = home_of(&java.java) else { return };
    if ["lib/server/classes.jsa", "bin/server/classes.jsa"].iter().any(|p| home.join(p).is_file()) {
        return;
    }
    // `javaw.exe` has no console; for a dump either works, but use `java.exe` when it is there.
    let exe = if cfg!(windows) { home.join("bin/java.exe") } else { java.java.clone() };
    let exe = if exe.is_file() { exe } else { java.java.clone() };
    let mut command = tokio::process::Command::new(exe);
    command
        .arg("-Xshare:dump")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    command.creation_flags(0x0800_0000);
    match tokio::time::timeout(Duration::from_secs(120), command.status()).await {
        Ok(Ok(status)) if status.success() => {
            log::info!("created the class data sharing archive of {}", home.display())
        }
        other => log::warn!("class data sharing archive not created: {other:?}"),
    }
}

/// A Java executable the user picked in the settings.
pub fn custom(path: &Path) -> Result<JavaInstall> {
    if !path.is_file() {
        return Err(coded("java.custom_missing", format!("{} does not exist", path.display())));
    }
    let major = home_of(path).and_then(|h| read_major(&h)).unwrap_or(0);
    Ok(JavaInstall { java: path.to_path_buf(), major, version: "custom".into() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn majors() {
        assert_eq!(parse_major("21.0.13.1"), Some(21));
        assert_eq!(parse_major("1.8.0_51"), Some(8));
        assert_eq!(parse_major("17"), Some(17));
        assert_eq!(parse_major("25-ea"), Some(25));
        assert_eq!(parse_major("x"), None);
    }

    #[test]
    fn manifest_format() {
        let manifest: RuntimeManifest = serde_json::from_str(
            r#"{"files":{"bin":{"type":"directory"},
                "bin/java":{"type":"file","executable":true,"downloads":{"raw":{"sha1":"a","size":1,"url":"https://r"},"lzma":{"sha1":"b","size":1,"url":"https://l"}}},
                "legal/x":{"type":"link","target":"../y"}}}"#,
        )
        .unwrap();
        assert_eq!(manifest.files.len(), 3);
        assert!(matches!(manifest.files["bin/java"], RuntimeFile::File { executable: true, .. }));
    }

    #[test]
    fn this_platform_is_known() {
        if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            assert_eq!(platform(), Some("linux"));
        }
    }
}
