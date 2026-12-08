//! The Modrinth library: search, project pages, versions and installing with dependencies.
//!
//! Requests go to `api.modrinth.com`, files and pictures come from `cdn.modrinth.com`; the launcher sends no
//! account data and no identifiers, only the search and the instance's game version and loader. Pictures are
//! fetched here and handed to the UI as data, so the window itself never contacts a third party.

use std::collections::HashSet;
use std::sync::Arc;

use base64::Engine;
use serde::{Deserialize, Serialize};

use crate::content::{self, Kind, Record};
use crate::download::{download_all, Download};
use crate::error::{coded, Result};
use crate::hash::Checksum;
use crate::instances::{Instance, Loader};
use crate::progress::{Cancel, Reporter, Stage};
use crate::{bundled, fsutil, hash, now_secs, Ctx};

pub const API: &str = "https://api.modrinth.com/v2";
const CDN: &str = "https://cdn.modrinth.com/";

/// Pictures are only fetched from Modrinth's own CDN hosts.
fn is_modrinth_cdn(url: &str) -> bool {
    url::Url::parse(url).is_ok_and(|u| {
        u.scheme() == "https" && matches!(u.host_str(), Some("cdn.modrinth.com" | "cdn-raw.modrinth.com"))
    })
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SearchQuery {
    pub query: String,
    /// `mod`, `resourcepack` or `shader`.
    pub project_type: String,
    pub game_version: Option<String>,
    pub loader: Option<String>,
    pub categories: Vec<String>,
    /// `relevance`, `downloads`, `follows`, `newest` or `updated`.
    pub sort: String,
    pub offset: u32,
    pub limit: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SearchResponse {
    pub hits: Vec<SearchHit>,
    pub offset: u32,
    pub limit: u32,
    pub total_hits: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SearchHit {
    pub project_id: String,
    pub slug: Option<String>,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub icon_url: Option<String>,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub follows: u64,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub display_categories: Vec<String>,
    pub project_type: String,
    #[serde(default)]
    pub date_modified: String,
    #[serde(default)]
    pub latest_version: Option<String>,
    #[serde(default)]
    pub color: Option<u32>,
    #[serde(default)]
    pub featured_gallery: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct License {
    pub id: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GalleryImage {
    pub url: String,
    #[serde(default)]
    pub featured: bool,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub slug: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub icon_url: Option<String>,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub followers: u64,
    #[serde(default)]
    pub categories: Vec<String>,
    pub project_type: String,
    #[serde(default)]
    pub license: Option<License>,
    #[serde(default)]
    pub source_url: Option<String>,
    #[serde(default)]
    pub issues_url: Option<String>,
    #[serde(default)]
    pub wiki_url: Option<String>,
    #[serde(default)]
    pub gallery: Vec<GalleryImage>,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub loaders: Vec<String>,
    #[serde(default)]
    pub updated: String,
    #[serde(default)]
    pub published: String,
    #[serde(default)]
    pub client_side: Option<String>,
    #[serde(default)]
    pub server_side: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hashes {
    pub sha1: Option<String>,
    pub sha512: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VersionFile {
    pub hashes: Hashes,
    pub url: String,
    pub filename: String,
    #[serde(default)]
    pub primary: bool,
    #[serde(default)]
    pub size: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Dependency {
    pub version_id: Option<String>,
    pub project_id: Option<String>,
    #[serde(default)]
    pub file_name: Option<String>,
    pub dependency_type: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Version {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub version_number: String,
    #[serde(default)]
    pub version_type: String,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub loaders: Vec<String>,
    #[serde(default)]
    pub date_published: String,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub featured: bool,
    pub files: Vec<VersionFile>,
    #[serde(default)]
    pub dependencies: Vec<Dependency>,
}

/// Something that was installed.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Installed {
    pub project_id: String,
    pub title: String,
    pub file: String,
    pub kind: Kind,
    pub dependency: bool,
}

fn check_id(id: &str) -> Result<()> {
    let ok =
        !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if ok {
        Ok(())
    } else {
        Err(coded("modrinth.invalid", "invalid project id"))
    }
}

async fn get<T: serde::de::DeserializeOwned>(ctx: &Ctx, url: &str, query: &[(&str, String)]) -> Result<T> {
    let response = ctx.http.get(url).query(query).send().await?;
    match response.status().as_u16() {
        404 => Err(coded("modrinth.not_found", "not found on Modrinth")),
        429 => Err(coded("modrinth.rate_limited", "Modrinth asks to slow down, try again in a minute")),
        _ => Ok(response.error_for_status()?.json().await?),
    }
}

/// The loaders a project of `kind` must support to work in `instance`.
pub fn loaders_for(kind: Kind, instance: &Instance) -> Vec<String> {
    match (kind, instance.loader) {
        (Kind::Mod, Loader::Fabric) => vec!["fabric".into()],
        (Kind::Mod, Loader::Vanilla) => vec!["minecraft".into()],
        (Kind::ResourcePack, _) => vec!["minecraft".into()],
        (Kind::ShaderPack, _) => vec!["iris".into(), "optifine".into(), "canvas".into()],
    }
}

pub async fn search(ctx: &Ctx, q: &SearchQuery) -> Result<SearchResponse> {
    let project_type = match q.project_type.as_str() {
        "resourcepack" | "shader" | "mod" => q.project_type.as_str(),
        _ => "mod",
    };
    let mut facets: Vec<Vec<String>> = vec![vec![format!("project_type:{project_type}")]];
    if let Some(version) = q.game_version.as_ref().filter(|v| !v.is_empty()) {
        facets.push(vec![format!("versions:{version}")]);
    }
    if project_type == "mod" {
        if let Some(loader) = q.loader.as_ref().filter(|l| !l.is_empty()) {
            facets.push(vec![format!("categories:{loader}")]);
        }
    }
    for category in q.categories.iter().filter(|c| !c.is_empty()).take(8) {
        facets.push(vec![format!("categories:{category}")]);
    }
    let index = match q.sort.as_str() {
        "downloads" | "follows" | "newest" | "updated" => q.sort.as_str(),
        _ => "relevance",
    };
    let query = [
        ("query", q.query.chars().take(200).collect::<String>()),
        ("facets", serde_json::to_string(&facets)?),
        ("index", index.to_owned()),
        ("offset", q.offset.min(10_000).to_string()),
        ("limit", q.limit.clamp(1, 50).to_string()),
    ];
    get(ctx, &format!("{API}/search"), &query).await
}

pub async fn project(ctx: &Ctx, id: &str) -> Result<Project> {
    check_id(id)?;
    get(ctx, &format!("{API}/project/{id}"), &[]).await
}

/// Versions of a project that fit the given loaders and game versions, newest first.
pub async fn versions(ctx: &Ctx, id: &str, loaders: &[String], game_versions: &[String]) -> Result<Vec<Version>> {
    check_id(id)?;
    let mut query = Vec::new();
    if !loaders.is_empty() {
        query.push(("loaders", serde_json::to_string(loaders)?));
    }
    if !game_versions.is_empty() {
        query.push(("game_versions", serde_json::to_string(game_versions)?));
    }
    get(ctx, &format!("{API}/project/{id}/version"), &query).await
}

pub async fn version(ctx: &Ctx, id: &str) -> Result<Version> {
    check_id(id)?;
    get(ctx, &format!("{API}/version/{id}"), &[]).await
}

/// The newest version that fits the instance (stable ones preferred).
pub async fn best_version(ctx: &Ctx, project_id: &str, kind: Kind, instance: &Instance) -> Result<Version> {
    let loaders = loaders_for(kind, instance);
    let list = versions(ctx, project_id, &loaders, std::slice::from_ref(&instance.game_version)).await?;
    let pick = list.iter().find(|v| v.version_type == "release").or(list.first()).cloned();
    pick.ok_or_else(|| coded("modrinth.no_version", format!("no version for Minecraft {}", instance.game_version)))
}

/// Installs a project (a given version, or the best fitting one) with its required dependencies.
pub async fn install(
    ctx: &Ctx,
    instance: &Instance,
    project_id: &str,
    version_id: Option<&str>,
    reporter: &Arc<Reporter>,
    cancel: &Cancel,
) -> Result<Vec<Installed>> {
    reporter.stage(Stage::Mods, 0, 0);
    let mut installed = Vec::new();
    let mut visited = HashSet::new();
    let mut queue: Vec<(String, Option<String>, bool)> =
        vec![(project_id.to_owned(), version_id.map(str::to_owned), false)];
    while let Some((project_id, version_id, dependency)) = queue.pop() {
        cancel.check()?;
        if !visited.insert(project_id.clone()) || visited.len() > 64 {
            continue;
        }
        let project = project(ctx, &project_id).await?;
        let kind = Kind::from_project_type(&project.project_type).ok_or_else(|| {
            coded("modrinth.unsupported", format!("{} projects cannot be installed", project.project_type))
        })?;
        if kind == Kind::Mod && instance.loader != Loader::Fabric {
            return Err(coded("content.needs_fabric", "mods need a Fabric instance"));
        }
        if dependency && already_installed(ctx, instance, &project) {
            continue;
        }
        let version = match &version_id {
            Some(id) => version(ctx, id).await?,
            None => best_version(ctx, &project.id, kind, instance).await?,
        };
        let file = version
            .files
            .iter()
            .find(|f| f.primary)
            .or(version.files.first())
            .ok_or_else(|| coded("modrinth.no_file", "version without file"))?;
        let stored = place(ctx, instance, kind, &project, &version, file, reporter, cancel).await?;
        installed.push(Installed {
            project_id: project.id.clone(),
            title: project.title.clone(),
            file: stored,
            kind,
            dependency,
        });
        for dep in version.dependencies.iter().filter(|d| d.dependency_type == "required") {
            match (&dep.project_id, &dep.version_id) {
                (Some(p), v) => queue.push((p.clone(), v.clone(), true)),
                (None, Some(v)) => {
                    let dep_version = self::version(ctx, v).await?;
                    queue.push((dep_version.project_id, Some(dep_version.id), true));
                }
                _ => {}
            }
        }
    }
    Ok(installed)
}

fn already_installed(ctx: &Ctx, instance: &Instance, project: &Project) -> bool {
    let index = content::load_index(&ctx.paths, &instance.id);
    let by_record = index.iter().any(|(key, r)| {
        r.project_id.as_deref() == Some(project.id.as_str()) && {
            let path = ctx.paths.game_dir(&instance.id).join(key);
            path.exists()
                || path
                    .with_file_name(format!("{}.disabled", path.file_name().unwrap_or_default().to_string_lossy()))
                    .exists()
        }
    });
    by_record
        || (project.id == bundled::FABRIC_API_PROJECT
            && content::has_mod(&ctx.paths, instance, bundled::FABRIC_API_MOD_ID))
}

#[allow(clippy::too_many_arguments)]
async fn place(
    ctx: &Ctx,
    instance: &Instance,
    kind: Kind,
    project: &Project,
    version: &Version,
    file: &VersionFile,
    reporter: &Arc<Reporter>,
    cancel: &Cancel,
) -> Result<String> {
    if !file.url.starts_with(CDN) && !is_modrinth_cdn(&file.url) {
        return Err(coded("modrinth.untrusted", "file is not hosted on Modrinth"));
    }
    let dir = ctx.paths.game_dir(&instance.id).join(kind.folder());
    std::fs::create_dir_all(&dir)?;
    let mut name = fsutil::safe_file_name(&file.filename);
    if kind == Kind::Mod && bundled::is_bundled_file(&name) {
        name = format!("modrinth-{name}");
    }
    let checksum = match (&file.hashes.sha512, &file.hashes.sha1) {
        (Some(sha512), _) => Checksum::sha512(sha512.clone()),
        (None, Some(sha1)) => Checksum::sha1(sha1.clone()),
        _ => return Err(coded("modrinth.no_hash", "file without checksum")),
    };
    // Replace an older file of the same project, keeping it switched off if it was.
    let mut index = content::load_index(&ctx.paths, &instance.id);
    let mut was_disabled = false;
    let old: Vec<String> = index
        .iter()
        .filter(|(key, r)| {
            r.project_id.as_deref() == Some(project.id.as_str()) && key.starts_with(&format!("{}/", kind.folder()))
        })
        .map(|(key, _)| key.clone())
        .collect();
    let target = dir.join(&name);
    download_all(
        &ctx.http,
        vec![Download::new(file.url.clone(), &target)
            .checksum(Some(checksum))
            .size((file.size > 0).then_some(file.size))],
        1,
        reporter,
        cancel,
    )
    .await?;
    for key in old {
        let old_name = key.split_once('/').map(|(_, n)| n.to_owned()).unwrap_or_default();
        if old_name != name {
            let path = dir.join(&old_name);
            let disabled = dir.join(format!("{old_name}.disabled"));
            was_disabled |= disabled.exists();
            let _ = fsutil::remove_all(&path);
            let _ = fsutil::remove_all(&disabled);
            index.remove(&key);
        }
    }
    let mut stored = name.clone();
    if was_disabled {
        stored = format!("{name}.disabled");
        std::fs::rename(&target, dir.join(&stored))?;
    }
    index.insert(
        format!("{}/{name}", kind.folder()),
        Record {
            source: "modrinth".into(),
            project_id: Some(project.id.clone()),
            version_id: Some(version.id.clone()),
            title: Some(project.title.clone()),
            icon_url: project.icon_url.clone().filter(|u| !u.is_empty()),
            added: now_secs(),
            checked: true,
        },
    );
    content::save_index(&ctx.paths, &instance.id, &index)?;
    log::info!("installed {} {} into {}", project.title, version.version_number, instance.id);
    Ok(stored)
}

/// The project ids installed in an instance (for "installed" badges).
pub fn installed_projects(ctx: &Ctx, instance: &Instance) -> Vec<String> {
    content::load_index(&ctx.paths, &instance.id)
        .iter()
        .filter(|(key, _)| {
            let path = ctx.paths.game_dir(&instance.id).join(key);
            path.exists() || std::path::PathBuf::from(format!("{}.disabled", path.display())).exists()
        })
        .filter_map(|(_, r)| r.project_id.clone())
        .collect()
}

/// Looks up files of an instance on Modrinth by their SHA-1 (also uploaded ones and files put into the folder
/// by hand), so that they get their project, title and logo. Every file is asked about once. Returns how many
/// files were recognised.
pub async fn identify(ctx: &Ctx, instance: &Instance, kind: Kind) -> Result<usize> {
    let dir = ctx.paths.game_dir(&instance.id).join(kind.folder());
    let index = content::load_index(&ctx.paths, &instance.id);
    let mut todo: Vec<(String, std::path::PathBuf)> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            if name.starts_with('.') || !path.is_file() || (kind == Kind::Mod && bundled::is_bundled_file(&name)) {
                continue;
            }
            let base = name.strip_suffix(".disabled").unwrap_or(&name).to_owned();
            let key = format!("{}/{base}", kind.folder());
            if index.get(&key).is_some_and(|r| r.checked || r.project_id.is_some()) {
                continue;
            }
            todo.push((key, path));
            if todo.len() >= 200 {
                break;
            }
        }
    }
    if todo.is_empty() {
        return Ok(0);
    }
    let hashed = tokio::task::spawn_blocking(move || {
        todo.into_iter()
            .filter_map(|(key, path)| hash::file_hash(&path, crate::hash::HashKind::Sha1).ok().map(|h| (h, key)))
            .collect::<Vec<_>>()
    })
    .await
    .map_err(|e| coded("internal", e.to_string()))?;
    let hashes: Vec<&String> = hashed.iter().map(|(h, _)| h).collect();
    let body = serde_json::json!({ "hashes": hashes, "algorithm": "sha1" });
    let response = ctx.http.post(format!("{API}/version_files")).json(&body).send().await?;
    let versions: std::collections::HashMap<String, Version> = response.error_for_status()?.json().await?;
    let ids: Vec<String> =
        versions.values().map(|v| v.project_id.clone()).collect::<HashSet<_>>().into_iter().collect();
    let projects: Vec<Project> = if ids.is_empty() {
        Vec::new()
    } else {
        get(ctx, &format!("{API}/projects"), &[("ids", serde_json::to_string(&ids)?)]).await?
    };
    let mut index = content::load_index(&ctx.paths, &instance.id);
    let mut found = 0;
    for (sha1, key) in hashed {
        let record = index.entry(key).or_insert_with(|| Record {
            source: "upload".into(),
            added: now_secs(),
            ..Record::default()
        });
        record.checked = true;
        if let Some(version) = versions.get(&sha1) {
            if let Some(project) = projects.iter().find(|p| p.id == version.project_id) {
                record.project_id = Some(project.id.clone());
                record.version_id = Some(version.id.clone());
                record.title = Some(project.title.clone());
                record.icon_url = project.icon_url.clone().filter(|u| !u.is_empty());
                found += 1;
            }
        }
    }
    content::save_index(&ctx.paths, &instance.id, &index)?;
    Ok(found)
}

/// A picture from Modrinth's CDN as a data URL (cached on disk).
pub async fn image(ctx: &Ctx, url: &str) -> Result<String> {
    if !is_modrinth_cdn(url) || url.len() > 512 {
        return Err(coded("modrinth.untrusted", "not a Modrinth picture"));
    }
    let cache = ctx.paths.cache().join("modrinth").join(hash::sha1(url.as_bytes()));
    let bytes = match std::fs::read(&cache) {
        Ok(bytes) => bytes,
        Err(_) => {
            let response = ctx.http.get(url).send().await?.error_for_status()?;
            if response.content_length().unwrap_or(0) > 4 * 1024 * 1024 {
                return Err(coded("image.too_large", "picture too large"));
            }
            let bytes = response.bytes().await?.to_vec();
            if bytes.len() > 4 * 1024 * 1024 {
                return Err(coded("image.too_large", "picture too large"));
            }
            fsutil::write_atomic(&cache, &bytes)?;
            bytes
        }
    };
    let mime = sniff(&bytes).ok_or_else(|| coded("image.unsupported", "unknown picture format"))?;
    Ok(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(&bytes)))
}

fn sniff(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG") {
        Some("image/png")
    } else if bytes.starts_with(b"GIF8") {
        Some("image/gif")
    } else if bytes.starts_with(b"\xFF\xD8") {
        Some("image/jpeg")
    } else if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        let head = String::from_utf8_lossy(&bytes[..bytes.len().min(256)]).to_ascii_lowercase();
        (head.contains("<svg")).then_some("image/svg+xml")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cdn_hosts() {
        assert!(is_modrinth_cdn("https://cdn.modrinth.com/data/AANobbMI/icon.png"));
        assert!(is_modrinth_cdn("https://cdn-raw.modrinth.com/data/x/icon.gif"));
        assert!(!is_modrinth_cdn("https://cdn.modrinth.com.evil.net/x.png"));
        assert!(!is_modrinth_cdn("http://cdn.modrinth.com/x.png"));
    }

    #[test]
    fn ids_and_sniffing() {
        assert!(check_id("P7dR8mSH").is_ok());
        assert!(check_id("fabric-api").is_ok());
        assert!(check_id("../x").is_err());
        assert_eq!(sniff(b"\x89PNG...."), Some("image/png"));
        assert_eq!(sniff(b"<?xml version=\"1.0\"?><svg>"), Some("image/svg+xml"));
        assert_eq!(sniff(b"<html>"), None);
    }

    #[test]
    fn loaders() {
        let mut inst = Instance::default();
        assert_eq!(loaders_for(Kind::Mod, &inst), ["fabric"]);
        assert_eq!(loaders_for(Kind::ResourcePack, &inst), ["minecraft"]);
        inst.loader = Loader::Vanilla;
        assert_eq!(loaders_for(Kind::ShaderPack, &inst).len(), 3);
    }

    /// Talks to the real Modrinth API: `cargo test -- --ignored modrinth_live`.
    #[tokio::test]
    #[ignore]
    async fn modrinth_live() {
        let dir = tempfile::tempdir().unwrap();
        let ctx = Ctx::new(crate::Paths::new(dir.path())).unwrap();
        let found = search(
            &ctx,
            &SearchQuery {
                query: "fabric api".into(),
                project_type: "mod".into(),
                game_version: Some("1.21.11".into()),
                loader: Some("fabric".into()),
                limit: 5,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(
            found.hits.iter().any(|h| h.project_id == bundled::FABRIC_API_PROJECT),
            "{:?}",
            found.hits.iter().map(|h| &h.title).collect::<Vec<_>>()
        );
        let inst = crate::instances::create(
            &ctx.paths,
            crate::instances::NewInstance {
                name: "Live".into(),
                game_version: "1.21.11".into(),
                loader: Loader::Fabric,
                loader_version: None,
                icon: None,
            },
        )
        .unwrap();
        // Mod Menu needs Fabric API? No - but it is a small, well known mod with dependencies resolved on Modrinth.
        let installed = install(&ctx, &inst, "mOgUt4GM", None, &Reporter::silent(), &Cancel::new()).await.unwrap();
        assert!(installed.iter().any(|i| i.project_id == "mOgUt4GM"));
        let listed = content::list(&ctx.paths, &inst, Kind::Mod).unwrap();
        assert!(listed.iter().any(|m| m.mod_id.as_deref() == Some("modmenu")), "{listed:?}");
        assert!(installed_projects(&ctx, &inst).contains(&"mOgUt4GM".to_string()));
        let icon = image(&ctx, found.hits[0].icon_url.as_deref().unwrap()).await.unwrap();
        assert!(icon.starts_with("data:image/"));

        // A file that did not come through the library (an upload) is recognised by its hash and gets its logo.
        let mods = ctx.paths.game_dir(&inst.id).join("mods");
        let menu = listed.iter().find(|m| m.mod_id.as_deref() == Some("modmenu")).unwrap();
        std::fs::copy(mods.join(&menu.file), mods.join("my-upload.jar")).unwrap();
        assert_eq!(identify(&ctx, &inst, Kind::Mod).await.unwrap(), 1);
        let upload = content::list(&ctx.paths, &inst, Kind::Mod)
            .unwrap()
            .into_iter()
            .find(|m| m.file == "my-upload.jar")
            .unwrap();
        assert_eq!(upload.project_id.as_deref(), Some("mOgUt4GM"));
        let logo = image(&ctx, upload.icon_url.as_deref().unwrap()).await.unwrap();
        assert!(logo.starts_with("data:image/"));
        // asked only once
        assert_eq!(identify(&ctx, &inst, Kind::Mod).await.unwrap(), 0);
    }
}
