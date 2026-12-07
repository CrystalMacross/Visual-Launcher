//! The Fabric loader: available versions and the launch profile that sits on top of a Minecraft version.

use std::collections::HashSet;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::error::{coded, Result};
use crate::mojang::{library_key, maven_path, VersionJson};
use crate::{fsutil, http, Ctx};

pub const META_URL: &str = "https://meta.fabricmc.net/v2";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LoaderVersion {
    pub version: String,
    pub stable: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameVersion {
    pub version: String,
    pub stable: bool,
}

#[derive(Deserialize)]
struct LoaderEntry {
    loader: LoaderVersion,
}

fn encode(segment: &str) -> String {
    url::form_urlencoded::byte_serialize(segment.as_bytes()).collect::<String>().replace('+', "%20")
}

/// Loader versions for a Minecraft version, newest first.
pub async fn loader_versions(ctx: &Ctx, game: &str) -> Result<Vec<LoaderVersion>> {
    let url = format!("{META_URL}/versions/loader/{}", encode(game));
    let cache = ctx.paths.meta().join("fabric").join(format!("loaders-{}.json", fsutil::safe_file_name(game)));
    let bytes = http::cached_bytes(&ctx.http, &url, &cache, Duration::from_secs(6 * 3600)).await?;
    let entries: Vec<LoaderEntry> = serde_json::from_slice(&bytes)?;
    Ok(entries.into_iter().map(|e| e.loader).collect())
}

/// Minecraft versions Fabric supports.
pub async fn game_versions(ctx: &Ctx) -> Result<Vec<GameVersion>> {
    let cache = ctx.paths.meta().join("fabric").join("game-versions.json");
    let bytes =
        http::cached_bytes(&ctx.http, &format!("{META_URL}/versions/game"), &cache, Duration::from_secs(6 * 3600))
            .await?;
    Ok(serde_json::from_slice(&bytes)?)
}

/// The newest stable loader for a Minecraft version.
pub async fn latest_loader(ctx: &Ctx, game: &str) -> Result<String> {
    let versions = loader_versions(ctx, game).await?;
    versions
        .iter()
        .find(|v| v.stable)
        .or(versions.first())
        .map(|v| v.version.clone())
        .ok_or_else(|| coded("fabric.unsupported", format!("Fabric does not support Minecraft {game}")))
}

/// The launch profile of `loader` on `game`. Profiles never change, so they are cached forever. Libraries
/// without a hash in the profile get the one Fabric's Maven publishes next to the jar.
pub async fn profile(ctx: &Ctx, game: &str, loader: &str) -> Result<VersionJson> {
    let cache = ctx
        .paths
        .meta()
        .join("fabric")
        .join("profiles")
        .join(fsutil::safe_file_name(game))
        .join(format!("{}.json", fsutil::safe_file_name(loader)));
    if let Ok(Some(profile)) = fsutil::read_json::<VersionJson>(&cache) {
        return Ok(profile);
    }
    let url = format!("{META_URL}/versions/loader/{}/{}/profile/json", encode(game), encode(loader));
    let response = ctx.http.get(&url).send().await?;
    if response.status() == reqwest::StatusCode::NOT_FOUND || response.status() == reqwest::StatusCode::BAD_REQUEST {
        return Err(coded("fabric.unsupported", format!("Fabric {loader} is not available for Minecraft {game}")));
    }
    let mut profile: VersionJson = response.error_for_status()?.json().await?;
    for lib in &mut profile.libraries {
        if lib.sha1.is_some() || lib.downloads.is_some() {
            continue;
        }
        let (Some(base), Some(path)) = (lib.url.clone(), maven_path(&lib.name)) else { continue };
        let base = if base.ends_with('/') { base } else { format!("{base}/") };
        let text = String::from_utf8_lossy(&http::get_bytes(&ctx.http, &format!("{base}{path}.sha1")).await?)
            .trim()
            .to_owned();
        let sha1 = text.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
        if sha1.len() != 40 || !sha1.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(coded("download.mismatch", format!("no checksum for {}", lib.name)));
        }
        lib.sha1 = Some(sha1);
    }
    fsutil::write_json(&cache, &profile)?;
    Ok(profile)
}

/// Puts a loader profile on top of the Minecraft version it inherits from.
pub fn merge(parent: VersionJson, child: VersionJson) -> VersionJson {
    let mut out = parent;
    out.id = child.id;
    out.inherits_from = None;
    if child.main_class.is_some() {
        out.main_class = child.main_class;
    }
    if let Some(args) = child.arguments {
        let mut merged = out.arguments.take().unwrap_or_default();
        merged.jvm.extend(args.jvm);
        merged.game.extend(args.game);
        out.arguments = Some(merged);
    }
    if child.minecraft_arguments.is_some() {
        out.minecraft_arguments = child.minecraft_arguments;
    }
    // The child's libraries win over the parent's versions of the same library.
    let keys: HashSet<String> = child.libraries.iter().map(|l| library_key(&l.name)).collect();
    let mut libraries = child.libraries;
    libraries.extend(out.libraries.into_iter().filter(|l| !keys.contains(&library_key(&l.name))));
    out.libraries = libraries;
    if child.asset_index.is_some() {
        out.asset_index = child.asset_index;
        out.assets = child.assets;
    }
    if child.java_version.is_some() {
        out.java_version = child.java_version;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merging() {
        let parent: VersionJson = serde_json::from_str(
            r#"{"id":"1.21.11","mainClass":"net.minecraft.client.main.Main",
                "arguments":{"game":["--username","${auth_player_name}"],"jvm":["-cp","${classpath}"]},
                "libraries":[{"name":"org.ow2.asm:asm:9.6"},{"name":"com.mojang:brigadier:1.3.10"}],
                "javaVersion":{"component":"java-runtime-delta","majorVersion":21}}"#,
        )
        .unwrap();
        let child: VersionJson = serde_json::from_str(
            r#"{"id":"fabric-loader-0.20.1-1.21.11","inheritsFrom":"1.21.11",
                "mainClass":"net.fabricmc.loader.impl.launch.knot.KnotClient",
                "arguments":{"game":[],"jvm":["-DFabricMcEmu= net.minecraft.client.main.Main "]},
                "libraries":[{"name":"org.ow2.asm:asm:9.10.1","url":"https://maven.fabricmc.net/"},
                             {"name":"net.fabricmc:fabric-loader:0.20.1","url":"https://maven.fabricmc.net/"}]}"#,
        )
        .unwrap();
        let merged = merge(parent, child);
        assert_eq!(merged.id, "fabric-loader-0.20.1-1.21.11");
        assert_eq!(merged.main_class.as_deref(), Some("net.fabricmc.loader.impl.launch.knot.KnotClient"));
        let names: Vec<&str> = merged.libraries.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(
            names,
            ["org.ow2.asm:asm:9.10.1", "net.fabricmc:fabric-loader:0.20.1", "com.mojang:brigadier:1.3.10"]
        );
        let args = merged.arguments.unwrap();
        assert_eq!(args.jvm.len(), 3);
        assert_eq!(merged.java_version.unwrap().major_version, 21);
    }
}
