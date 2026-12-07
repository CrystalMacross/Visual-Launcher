//! Mojang's version manifest, version files, libraries and assets.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::download::{Download, Verify};
use crate::error::{coded, Result};
use crate::rules::{self, Environment, Rule};
use crate::{fsutil, hash, http, Ctx, Paths};

pub const MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
pub const LIBRARIES_URL: &str = "https://libraries.minecraft.net/";
pub const RESOURCES_URL: &str = "https://resources.download.minecraft.net/";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VersionManifest {
    pub latest: Latest,
    pub versions: Vec<ManifestEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Latest {
    pub release: String,
    pub snapshot: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestEntry {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub url: String,
    #[serde(default)]
    pub release_time: String,
    #[serde(default)]
    pub sha1: Option<String>,
}

/// A version file (`1.21.11.json`) or a loader profile that inherits from one.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionJson {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inherits_from: Option<String>,
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main_class: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arguments: Option<Arguments>,
    /// Pre-1.13 versions: one string of game arguments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minecraft_arguments: Option<String>,
    #[serde(default)]
    pub libraries: Vec<Library>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_index: Option<AssetIndexRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assets: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub downloads: Option<VersionDownloads>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub java_version: Option<JavaVersionRef>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Arguments {
    #[serde(default)]
    pub game: Vec<Argument>,
    #[serde(default)]
    pub jvm: Vec<Argument>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Argument {
    Plain(String),
    Ruled { rules: Vec<Rule>, value: ArgValue },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ArgValue {
    One(String),
    Many(Vec<String>),
}

impl Argument {
    /// The strings this argument contributes on this computer.
    pub fn values(&self, env: &Environment) -> Vec<String> {
        match self {
            Argument::Plain(s) => vec![s.clone()],
            Argument::Ruled { rules, value } if rules::allowed(rules, env) => match value {
                ArgValue::One(s) => vec![s.clone()],
                ArgValue::Many(v) => v.clone(),
            },
            Argument::Ruled { .. } => Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Library {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub downloads: Option<LibraryDownloads>,
    /// Maven repository (Fabric style libraries).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha1: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<Rule>,
    /// Pre-1.19 native libraries: os name -> classifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub natives: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extract: Option<Extract>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LibraryDownloads {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact: Option<Artifact>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classifiers: Option<BTreeMap<String, Artifact>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Artifact {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha1: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(default)]
    pub url: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Extract {
    #[serde(default)]
    pub exclude: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetIndexRef {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_size: Option<u64>,
    pub url: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct VersionDownloads {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<Artifact>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaVersionRef {
    pub component: String,
    pub major_version: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AssetIndex {
    #[serde(default)]
    pub objects: BTreeMap<String, AssetObject>,
    #[serde(default, rename = "virtual")]
    pub is_virtual: bool,
    #[serde(default)]
    pub map_to_resources: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AssetObject {
    pub hash: String,
    pub size: u64,
}

impl VersionJson {
    /// The Java runtime this version wants (very old versions do not say: they need Java 8).
    pub fn java(&self) -> JavaVersionRef {
        self.java_version.clone().unwrap_or(JavaVersionRef { component: "jre-legacy".into(), major_version: 8 })
    }
}

/// `true` if `path` was modified less than `max_age` ago.
fn fresh(path: &Path, max_age: Duration) -> bool {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age < max_age)
}

/// The list of all Minecraft versions; cached, and used from the cache when offline.
pub async fn manifest(ctx: &Ctx, max_age: Duration) -> Result<VersionManifest> {
    let path = ctx.paths.meta().join("version_manifest_v2.json");
    if fresh(&path, max_age) {
        if let Ok(Some(manifest)) = fsutil::read_json(&path) {
            return Ok(manifest);
        }
    }
    match http::get_bytes(&ctx.http, MANIFEST_URL).await {
        Ok(bytes) => {
            let manifest: VersionManifest = serde_json::from_slice(&bytes)?;
            fsutil::write_atomic(&path, &bytes)?;
            Ok(manifest)
        }
        Err(e) => match fsutil::read_json::<VersionManifest>(&path) {
            Ok(Some(manifest)) => {
                log::warn!("version list not reachable, using the cached one: {e}");
                Ok(manifest)
            }
            _ => Err(e),
        },
    }
}

/// The version file of `id`, checked against the manifest's hash. A cached copy is used when it still matches
/// the manifest, or when the manifest cannot be reached.
pub async fn version_json(ctx: &Ctx, id: &str) -> Result<(VersionJson, String)> {
    let path = ctx.paths.meta().join("versions").join(format!("{}.json", fsutil::safe_file_name(id)));
    let cached = std::fs::read(&path).ok();
    let manifest = match manifest(ctx, Duration::from_secs(3600)).await {
        Ok(m) if m.versions.iter().any(|v| v.id == id) => Some(m),
        Ok(_) => manifest(ctx, Duration::ZERO).await.ok(),
        Err(e) => {
            if let Some(bytes) = &cached {
                log::warn!("using cached version file of {id}: {e}");
                return Ok((serde_json::from_slice(bytes)?, hash::sha1(bytes)));
            }
            return Err(e);
        }
    };
    let entry = manifest
        .as_ref()
        .and_then(|m| m.versions.iter().find(|v| v.id == id))
        .ok_or_else(|| coded("version.unknown", format!("unknown Minecraft version {id}")))?;
    if let Some(bytes) = &cached {
        let sha1 = hash::sha1(bytes);
        if entry.sha1.as_deref().is_none_or(|expected| expected == sha1) {
            return Ok((serde_json::from_slice(bytes)?, sha1));
        }
    }
    let bytes = http::get_bytes(&ctx.http, &entry.url).await?;
    let sha1 = hash::sha1(&bytes);
    if entry.sha1.as_deref().is_some_and(|expected| expected != sha1) {
        return Err(coded("download.mismatch", format!("version file of {id} does not match its checksum")));
    }
    let version: VersionJson = serde_json::from_slice(&bytes)?;
    fsutil::write_atomic(&path, &bytes)?;
    Ok((version, sha1))
}

/// `group:artifact:version[:classifier][@ext]` -> `group/path/artifact/version/artifact-version[-classifier].ext`
pub fn maven_path(name: &str) -> Option<String> {
    let (coords, ext) = name.split_once('@').unwrap_or((name, "jar"));
    let parts: Vec<&str> = coords.split(':').collect();
    if parts.len() < 3 || parts.iter().any(|p| p.is_empty() || p.contains("..") || p.contains('\\')) {
        return None;
    }
    let (group, artifact, version) = (parts[0], parts[1], parts[2]);
    let file = match parts.get(3) {
        Some(classifier) => format!("{artifact}-{version}-{classifier}.{ext}"),
        None => format!("{artifact}-{version}.{ext}"),
    };
    Some(format!("{}/{artifact}/{version}/{file}", group.replace('.', "/")))
}

/// `group:artifact[:classifier]`: libraries with the same key are the same library in another version.
pub fn library_key(name: &str) -> String {
    let coords = name.split('@').next().unwrap_or(name);
    let parts: Vec<&str> = coords.split(':').collect();
    match parts.len() {
        0..=2 => coords.to_owned(),
        3 => format!("{}:{}", parts[0], parts[1]),
        _ => format!("{}:{}:{}", parts[0], parts[1], parts[3]),
    }
}

/// A relative path from a version file, made safe to join to our folders.
fn safe_relative(path: &str) -> Option<&str> {
    let ok = !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains(':')
        && path.split('/').all(|part| !part.is_empty() && part != "." && part != "..");
    ok.then_some(path)
}

/// What the libraries of a version need: files to download, the class path, and old-style natives to unpack.
#[derive(Debug, Default)]
pub struct ResolvedLibraries {
    pub downloads: Vec<Download>,
    pub classpath: Vec<PathBuf>,
    /// Native jars to unpack (pre-1.19 versions) with the paths to leave out.
    pub natives: Vec<(PathBuf, Vec<String>)>,
}

pub fn resolve_libraries(paths: &Paths, libraries: &[Library], env: &Environment) -> Result<ResolvedLibraries> {
    let root = paths.libraries();
    let mut out = ResolvedLibraries::default();
    let mut seen = HashSet::new();
    for lib in libraries {
        if !rules::allowed(&lib.rules, env) {
            continue;
        }
        let downloads = lib.downloads.clone().unwrap_or_default();

        // Old-style natives: a classifier per operating system, unpacked into the natives folder.
        if let Some(natives) = &lib.natives {
            if let Some(classifier) = natives.get(env.os) {
                let classifier = classifier.replace("${arch}", if env.arch == "x86" { "32" } else { "64" });
                let artifact = downloads.classifiers.as_ref().and_then(|c| c.get(&classifier));
                let rel = artifact
                    .and_then(|a| a.path.clone())
                    .or_else(|| maven_path(&format!("{}:{classifier}", lib.name)))
                    .ok_or_else(|| coded("version.broken", format!("bad library {}", lib.name)))?;
                let rel = safe_relative(&rel).ok_or_else(|| coded("version.broken", format!("bad path {rel}")))?;
                let path = root.join(rel);
                let url = artifact.map(|a| a.url.clone()).unwrap_or_else(|| format!("{LIBRARIES_URL}{rel}"));
                if seen.insert(path.clone()) {
                    out.downloads.push(
                        Download::new(url, &path)
                            .sha1(artifact.and_then(|a| a.sha1.as_deref()))
                            .size(artifact.and_then(|a| a.size)),
                    );
                    out.natives.push((path, lib.extract.clone().unwrap_or_default().exclude));
                }
            }
            if downloads.artifact.is_none() {
                continue;
            }
        }

        let (rel, url, sha1, size) = match &downloads.artifact {
            Some(artifact) => {
                let rel = artifact
                    .path
                    .clone()
                    .or_else(|| maven_path(&lib.name))
                    .ok_or_else(|| coded("version.broken", format!("bad library {}", lib.name)))?;
                (rel, artifact.url.clone(), artifact.sha1.clone(), artifact.size)
            }
            None => {
                let rel = maven_path(&lib.name)
                    .ok_or_else(|| coded("version.broken", format!("bad library {}", lib.name)))?;
                let base = lib.url.clone().unwrap_or_else(|| LIBRARIES_URL.to_owned());
                let base = if base.ends_with('/') { base } else { format!("{base}/") };
                let url = format!("{base}{rel}");
                (rel, url, lib.sha1.clone(), lib.size)
            }
        };
        let rel = safe_relative(&rel).ok_or_else(|| coded("version.broken", format!("bad path {rel}")))?;
        let path = root.join(rel);
        if !seen.insert(path.clone()) {
            continue;
        }
        if !url.is_empty() {
            out.downloads.push(Download::new(url, &path).sha1(sha1.as_deref()).size(size));
        }
        out.classpath.push(path);
    }
    Ok(out)
}

/// The asset index of a version, downloaded once and checked against its hash.
pub async fn asset_index(ctx: &Ctx, index: &AssetIndexRef) -> Result<AssetIndex> {
    let path = ctx.paths.assets().join("indexes").join(format!("{}.json", fsutil::safe_file_name(&index.id)));
    if let Ok(bytes) = std::fs::read(&path) {
        if bytes.len() as u64 == index.size && hash::sha1(&bytes) == index.sha1 {
            return Ok(serde_json::from_slice(&bytes)?);
        }
    }
    let bytes = http::get_bytes(&ctx.http, &index.url).await?;
    if hash::sha1(&bytes) != index.sha1 {
        return Err(coded("download.mismatch", format!("asset index {} does not match its checksum", index.id)));
    }
    fsutil::write_atomic(&path, &bytes)?;
    Ok(serde_json::from_slice(&bytes)?)
}

/// One download per asset object (assets are stored under their hash, so they are shared by all versions).
pub fn asset_downloads(paths: &Paths, index: &AssetIndex) -> Vec<Download> {
    let objects = paths.assets().join("objects");
    let mut seen = HashSet::new();
    index
        .objects
        .values()
        .filter(|o| o.hash.len() == 40 && o.hash.bytes().all(|b| b.is_ascii_hexdigit()) && seen.insert(o.hash.clone()))
        .map(|o| {
            let prefix = &o.hash[..2];
            Download::new(format!("{RESOURCES_URL}{prefix}/{}", o.hash), objects.join(prefix).join(&o.hash))
                .sha1(Some(&o.hash))
                .size(Some(o.size))
                .verify(Verify::Size)
        })
        .collect()
}

/// Very old versions read assets by name instead of by hash: copy them into place.
pub fn materialize_legacy_assets(paths: &Paths, index_id: &str, index: &AssetIndex, game_dir: &Path) -> Result<()> {
    if !index.is_virtual && !index.map_to_resources {
        return Ok(());
    }
    let objects = paths.assets().join("objects");
    let target =
        if index.map_to_resources { game_dir.join("resources") } else { paths.assets().join("virtual").join(index_id) };
    for (name, object) in &index.objects {
        let Some(name) = safe_relative(name) else { continue };
        let dest = target.join(name);
        if dest.metadata().map(|m| m.len() == object.size).unwrap_or(false) {
            continue;
        }
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(objects.join(&object.hash[..2]).join(&object.hash), &dest)?;
    }
    Ok(())
}

/// Unpacks old-style native jars (pre-1.19) into `dir`.
pub fn extract_natives(natives: &[(PathBuf, Vec<String>)], dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    for (jar, exclude) in natives {
        let file = std::fs::File::open(jar)?;
        let mut archive = zip::ZipArchive::new(std::io::BufReader::new(file))?;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            let name = entry.name()?.into_owned();
            if entry.is_dir() || exclude.iter().any(|e| name.starts_with(e.as_str())) || name.starts_with("META-INF/") {
                continue;
            }
            let Some(rel) = entry.enclosed_name() else { continue };
            let dest = dir.join(rel);
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)?;
            }
            if dest.metadata().map(|m| m.len() == entry.size()).unwrap_or(false) {
                continue;
            }
            let mut out = std::fs::File::create(&dest)?;
            std::io::copy(&mut entry, &mut out)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maven_paths() {
        assert_eq!(maven_path("org.lwjgl:lwjgl:3.3.3").unwrap(), "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar");
        assert_eq!(
            maven_path("org.lwjgl:lwjgl:3.3.3:natives-windows").unwrap(),
            "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows.jar"
        );
        assert_eq!(maven_path("a.b:c:1@zip").unwrap(), "a/b/c/1/c-1.zip");
        assert!(maven_path("a:b").is_none());
        assert!(maven_path("a:..:1").is_none());
        assert_eq!(library_key("org.lwjgl:lwjgl:3.3.3:natives-linux"), "org.lwjgl:lwjgl:natives-linux");
        assert_eq!(library_key("org.ow2.asm:asm:9.9"), "org.ow2.asm:asm");
    }

    fn env(os: &'static str) -> Environment {
        Environment { os, os_version: "10.0".into(), arch: "x86_64", features: Default::default() }
    }

    #[test]
    fn libraries() {
        let libs: Vec<Library> = serde_json::from_str(
            r#"[
            {"name":"com.mojang:brigadier:1.3.10","downloads":{"artifact":{"path":"com/mojang/brigadier/1.3.10/brigadier-1.3.10.jar","sha1":"aa","size":1,"url":"https://libraries.minecraft.net/com/mojang/brigadier/1.3.10/brigadier-1.3.10.jar"}}},
            {"name":"org.lwjgl:lwjgl:3.3.3:natives-windows","downloads":{"artifact":{"path":"org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows.jar","sha1":"bb","size":2,"url":"https://x/y.jar"}},"rules":[{"action":"allow","os":{"name":"windows"}}]},
            {"name":"net.fabricmc:fabric-loader:0.20.1","url":"https://maven.fabricmc.net/"},
            {"name":"org.lwjgl.lwjgl:lwjgl-platform:2.9.4","natives":{"linux":"natives-linux","windows":"natives-windows-${arch}"},"extract":{"exclude":["META-INF/"]},
             "downloads":{"classifiers":{"natives-windows-64":{"path":"org/lwjgl/lwjgl/lwjgl-platform/2.9.4/lwjgl-platform-2.9.4-natives-windows-64.jar","sha1":"cc","size":3,"url":"https://x/n.jar"}}}},
            {"name":"evil:evil:1","downloads":{"artifact":{"path":"../../evil.jar","url":"https://x/e.jar"}}}
        ]"#,
        )
        .unwrap();
        let paths = Paths::new("/data");
        // the path traversal is refused
        assert!(resolve_libraries(&paths, &libs, &env("linux")).is_err());

        let libs = &libs[..4];
        let linux = resolve_libraries(&paths, libs, &env("linux")).unwrap();
        assert_eq!(linux.classpath.len(), 2, "{:?}", linux.classpath);
        assert!(linux.classpath[1].ends_with("net/fabricmc/fabric-loader/0.20.1/fabric-loader-0.20.1.jar"));
        assert_eq!(
            linux.downloads[1].url,
            "https://maven.fabricmc.net/net/fabricmc/fabric-loader/0.20.1/fabric-loader-0.20.1.jar"
        );
        assert_eq!(linux.natives.len(), 1);

        let windows = resolve_libraries(&paths, libs, &env("windows")).unwrap();
        assert_eq!(windows.classpath.len(), 3);
        assert_eq!(windows.natives.len(), 1);
        assert!(windows.natives[0].0.ends_with("lwjgl-platform-2.9.4-natives-windows-64.jar"));
        assert_eq!(windows.downloads.iter().find(|d| d.url == "https://x/n.jar").unwrap().size, Some(3));
    }

    #[test]
    fn arguments() {
        let args: Arguments = serde_json::from_str(
            r#"{"game":["--username","${auth_player_name}",{"rules":[{"action":"allow","features":{"has_custom_resolution":true}}],"value":["--width","${resolution_width}"]}],
                "jvm":[{"rules":[{"action":"allow","os":{"name":"osx"}}],"value":"-XstartOnFirstThread"},"-cp","${classpath}"]}"#,
        )
        .unwrap();
        let mac = env("osx");
        let jvm: Vec<String> = args.jvm.iter().flat_map(|a| a.values(&mac)).collect();
        assert_eq!(jvm, ["-XstartOnFirstThread", "-cp", "${classpath}"]);
        let game: Vec<String> = args.game.iter().flat_map(|a| a.values(&mac)).collect();
        assert_eq!(game, ["--username", "${auth_player_name}"]);
        let wide = env("linux").with_feature("has_custom_resolution", true);
        assert_eq!(args.game.iter().flat_map(|a| a.values(&wide)).count(), 4);
    }

    #[test]
    fn assets() {
        let index: AssetIndex = serde_json::from_str(
            r#"{"objects":{"a/b.ogg":{"hash":"0123456789abcdef0123456789abcdef01234567","size":5},
                           "c.ogg":{"hash":"0123456789abcdef0123456789abcdef01234567","size":5},
                           "bad":{"hash":"../../x","size":1}}}"#,
        )
        .unwrap();
        let downloads = asset_downloads(&Paths::new("/d"), &index);
        assert_eq!(downloads.len(), 1);
        assert_eq!(
            downloads[0].url,
            "https://resources.download.minecraft.net/01/0123456789abcdef0123456789abcdef01234567"
        );
        assert_eq!(downloads[0].verify, Verify::Size);
    }
}
