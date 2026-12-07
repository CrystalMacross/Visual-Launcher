//! Getting a Minecraft version (optionally with Fabric) ready to start.
//!
//! The first start downloads and checks everything. The result is remembered, so later starts only check that
//! the files on the class path are still there with the right size: no network, no hashing, a few
//! milliseconds. A full check runs again in the background from time to time (and when a file is missing).

use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::download::{download_all, Download};
use crate::error::{coded, Result};
use crate::progress::{Cancel, Reporter, Stage};
use crate::rules::Environment;
use crate::{fabric, fsutil, mojang, now_secs, Ctx, Paths, LAUNCHER_VERSION};

/// A version ready to start.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Prepared {
    pub key: String,
    pub game_version: String,
    pub loader_version: Option<String>,
    /// The merged version file (Minecraft plus loader).
    pub version: mojang::VersionJson,
    /// Hash of Mojang's version file when it was prepared; a different one in the manifest means an update.
    pub version_sha1: String,
    pub classpath: Vec<PathBuf>,
    pub sizes: Vec<u64>,
    pub natives_dir: PathBuf,
    pub asset_index: String,
    pub legacy_assets: bool,
    pub java_component: String,
    pub java_major: u32,
    pub verified_at: u64,
    pub launcher_version: String,
}

pub fn key(game_version: &str, loader_version: Option<&str>) -> String {
    let key = match loader_version {
        Some(loader) => format!("{game_version}-fabric-{loader}"),
        None => game_version.to_owned(),
    };
    fsutil::safe_file_name(&key)
}

fn cache_file(paths: &Paths, key: &str) -> PathBuf {
    paths.meta().join("prepared").join(format!("{key}.json"))
}

/// The remembered preparation, if every class path file is still in place.
pub fn quick(paths: &Paths, key: &str) -> Option<Prepared> {
    let prepared: Prepared = fsutil::read_json(&cache_file(paths, key)).ok().flatten()?;
    if prepared.launcher_version != LAUNCHER_VERSION || prepared.classpath.len() != prepared.sizes.len() {
        return None;
    }
    let intact = prepared
        .classpath
        .iter()
        .zip(&prepared.sizes)
        .all(|(path, size)| std::fs::metadata(path).map(|m| m.len() == *size).unwrap_or(false));
    intact.then_some(prepared)
}

/// Forget the preparation, so that the next start checks everything again.
pub fn invalidate(paths: &Paths, key: &str) {
    let _ = std::fs::remove_file(cache_file(paths, key));
}

/// Downloads and checks everything `game_version` (with Fabric `loader_version`) needs.
pub async fn prepare(
    ctx: &Ctx,
    game_version: &str,
    loader_version: Option<&str>,
    reporter: &Arc<Reporter>,
    cancel: &Cancel,
) -> Result<Prepared> {
    let key = key(game_version, loader_version);
    reporter.stage(Stage::Metadata, 0, 0);
    let (vanilla, version_sha1) = mojang::version_json(ctx, game_version).await?;
    let client = vanilla
        .downloads
        .as_ref()
        .and_then(|d| d.client.clone())
        .ok_or_else(|| coded("version.broken", format!("{game_version} has no client download")))?;
    let version = match loader_version {
        Some(loader) => fabric::merge(vanilla, fabric::profile(ctx, game_version, loader).await?),
        None => vanilla,
    };
    cancel.check()?;

    let env = Environment::current();
    let libraries = mojang::resolve_libraries(&ctx.paths, &version.libraries, &env)?;
    let client_jar = ctx.paths.client_jar(game_version);
    let mut downloads = libraries.downloads;
    downloads.push(Download::new(client.url.clone(), &client_jar).sha1(client.sha1.as_deref()).size(client.size));
    let mut classpath = libraries.classpath;
    classpath.push(client_jar);

    let index_ref = version.asset_index.clone().ok_or_else(|| coded("version.broken", "version without assets"))?;
    let index = mojang::asset_index(ctx, &index_ref).await?;
    cancel.check()?;

    reporter.stage(Stage::Libraries, 0, 0);
    download_all(&ctx.http, downloads, ctx.concurrency, reporter, cancel).await?;
    reporter.stage(Stage::Assets, 0, 0);
    download_all(&ctx.http, mojang::asset_downloads(&ctx.paths, &index), ctx.concurrency, reporter, cancel).await?;

    let natives_dir = ctx.paths.natives(&version.id);
    std::fs::create_dir_all(&natives_dir)?;
    if !libraries.natives.is_empty() {
        let natives = libraries.natives.clone();
        let dir = natives_dir.clone();
        tokio::task::spawn_blocking(move || mojang::extract_natives(&natives, &dir))
            .await
            .map_err(|e| coded("internal", e.to_string()))??;
    }
    if index.is_virtual && !index.map_to_resources {
        // 1.6 - 1.7.2 read assets by name from a shared folder (older ones from the game folder, see `play`).
        mojang::materialize_legacy_assets(&ctx.paths, &index_ref.id, &index, ctx.paths.root())?;
    }

    let sizes = classpath.iter().map(|p| std::fs::metadata(p).map(|m| m.len())).collect::<std::io::Result<Vec<_>>>()?;
    let java = version.java();
    let prepared = Prepared {
        key: key.clone(),
        game_version: game_version.to_owned(),
        loader_version: loader_version.map(str::to_owned),
        version,
        version_sha1,
        classpath,
        sizes,
        natives_dir,
        asset_index: index_ref.id.clone(),
        legacy_assets: index.map_to_resources,
        java_component: java.component,
        java_major: java.major_version,
        verified_at: now_secs(),
        launcher_version: LAUNCHER_VERSION.to_owned(),
    };
    fsutil::write_json(&cache_file(&ctx.paths, &key), &prepared)?;
    Ok(prepared)
}

/// The quick path if possible, otherwise the full preparation.
pub async fn ensure(
    ctx: &Ctx,
    game_version: &str,
    loader_version: Option<&str>,
    reporter: &Arc<Reporter>,
    cancel: &Cancel,
) -> Result<Prepared> {
    if let Some(prepared) = quick(&ctx.paths, &key(game_version, loader_version)) {
        return Ok(prepared);
    }
    prepare(ctx, game_version, loader_version, reporter, cancel).await
}

/// Whether a full check is due (once a day), e.g. to pick up a fixed library or repair a deleted asset.
pub fn needs_recheck(paths: &Paths, key: &str) -> bool {
    match fsutil::read_json::<Prepared>(&cache_file(paths, key)).ok().flatten() {
        Some(p) => now_secs().saturating_sub(p.verified_at) > 24 * 3600 || p.launcher_version != LAUNCHER_VERSION,
        None => true,
    }
}
