//! Mods, resource packs and shader packs of an instance: listing, uploading, switching on and off, removing.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{coded, Result};
use crate::instances::{Instance, Loader};
use crate::{bundled, fsutil, icon, now_secs, Paths};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Mod,
    ResourcePack,
    ShaderPack,
}

impl Kind {
    pub fn folder(self) -> &'static str {
        match self {
            Kind::Mod => "mods",
            Kind::ResourcePack => "resourcepacks",
            Kind::ShaderPack => "shaderpacks",
        }
    }
    pub fn from_project_type(project_type: &str) -> Option<Kind> {
        match project_type {
            "mod" => Some(Kind::Mod),
            "resourcepack" => Some(Kind::ResourcePack),
            "shader" => Some(Kind::ShaderPack),
            _ => None,
        }
    }
}

/// Where a file came from (kept in the instance's `content.json`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Record {
    /// `modrinth` or `upload`.
    pub source: String,
    pub project_id: Option<String>,
    pub version_id: Option<String>,
    pub title: Option<String>,
    pub icon_url: Option<String>,
    pub added: u64,
    /// The file was already looked up on Modrinth by its hash (found or not), so it is not asked again.
    pub checked: bool,
}

/// `folder/file name` (without `.disabled`) -> record.
pub type Index = BTreeMap<String, Record>;

fn index_path(paths: &Paths, id: &str) -> PathBuf {
    paths.instance(id).join("content.json")
}

pub fn load_index(paths: &Paths, id: &str) -> Index {
    fsutil::read_json(&index_path(paths, id)).ok().flatten().unwrap_or_default()
}

pub fn save_index(paths: &Paths, id: &str, index: &Index) -> Result<()> {
    fsutil::write_json(&index_path(paths, id), index)
}

fn index_key(kind: Kind, file: &str) -> String {
    format!("{}/{}", kind.folder(), file.strip_suffix(".disabled").unwrap_or(file))
}

pub fn set_record(paths: &Paths, id: &str, kind: Kind, file: &str, record: Record) -> Result<()> {
    let mut index = load_index(paths, id);
    index.insert(index_key(kind, file), record);
    save_index(paths, id, &index)
}

/// One entry of a content list.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub file: String,
    pub kind: Kind,
    pub enabled: bool,
    pub name: String,
    pub version: Option<String>,
    pub description: Option<String>,
    pub authors: Vec<String>,
    pub mod_id: Option<String>,
    /// Icon from inside the file, as a data URL.
    pub icon: Option<String>,
    pub size: u64,
    pub is_dir: bool,
    /// `bundled`, `modrinth` or `upload`.
    pub source: String,
    pub project_id: Option<String>,
    pub icon_url: Option<String>,
}

/// Information read from a mod or pack.
#[derive(Clone, Debug, Default)]
struct Meta {
    name: Option<String>,
    version: Option<String>,
    description: Option<String>,
    authors: Vec<String>,
    mod_id: Option<String>,
    icon_png: Option<Vec<u8>>,
}

const MAX_META: u64 = 2 * 1024 * 1024;

fn read_entry(archive: &mut zip::ZipArchive<std::fs::File>, name: &str) -> Option<Vec<u8>> {
    let entry = archive.by_name(name).ok()?;
    if entry.size() > MAX_META {
        return None;
    }
    let mut out = Vec::with_capacity(entry.size() as usize);
    entry.take(MAX_META).read_to_end(&mut out).ok()?;
    Some(out)
}

/// Plain text of a Minecraft text component (`"x"`, `{"text": "x", "extra": [...]}` or a list), without `§` codes.
pub fn component_text(value: &Value) -> String {
    fn walk(value: &Value, out: &mut String) {
        match value {
            Value::String(s) => out.push_str(s),
            Value::Array(items) => items.iter().for_each(|v| walk(v, out)),
            Value::Object(map) => {
                if let Some(text) = map.get("text").or(map.get("translate")) {
                    walk(text, out);
                }
                if let Some(extra) = map.get("extra") {
                    walk(extra, out);
                }
            }
            Value::Number(n) => out.push_str(&n.to_string()),
            _ => {}
        }
    }
    let mut raw = String::new();
    walk(value, &mut raw);
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            chars.next();
        } else {
            out.push(c);
        }
    }
    out.trim().to_owned()
}

fn fabric_meta(json: &[u8]) -> Option<Meta> {
    let value: Value = serde_json::from_slice(json).ok()?;
    let text = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_owned);
    let authors = value
        .get("authors")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|a| {
                    a.as_str().map(str::to_owned).or_else(|| a.get("name").and_then(Value::as_str).map(str::to_owned))
                })
                .collect()
        })
        .unwrap_or_default();
    Some(Meta {
        name: text("name"),
        version: text("version"),
        description: text("description"),
        authors,
        mod_id: text("id"),
        icon_png: None,
    })
}

/// The icon path a `fabric.mod.json` names: a path, or sizes mapped to paths (the largest up to 128 wins).
fn fabric_icon_path(json: &[u8]) -> Option<String> {
    let value: Value = serde_json::from_slice(json).ok()?;
    match value.get("icon")? {
        Value::String(path) => Some(path.clone()),
        Value::Object(map) => {
            let mut sizes: Vec<(u32, String)> =
                map.iter().filter_map(|(k, v)| Some((k.parse().ok()?, v.as_str()?.to_owned()))).collect();
            sizes.sort();
            sizes.iter().rev().find(|(s, _)| *s <= 128).or(sizes.first()).map(|(_, p)| p.clone())
        }
        _ => None,
    }
}

fn read_mod(path: &Path) -> Meta {
    let Ok(file) = std::fs::File::open(path) else { return Meta::default() };
    let Ok(mut archive) = zip::ZipArchive::new(file) else { return Meta::default() };
    let Some(json) = read_entry(&mut archive, "fabric.mod.json") else { return Meta::default() };
    let mut meta = fabric_meta(&json).unwrap_or_default();
    if let Some(icon_path) = fabric_icon_path(&json) {
        meta.icon_png = read_entry(&mut archive, icon_path.trim_start_matches('/'));
    }
    meta
}

fn read_pack(path: &Path) -> Meta {
    let mut meta = Meta::default();
    let (mcmeta, png) = if path.is_dir() {
        (std::fs::read(path.join("pack.mcmeta")).ok(), std::fs::read(path.join("pack.png")).ok())
    } else {
        let Ok(file) = std::fs::File::open(path) else { return meta };
        let Ok(mut archive) = zip::ZipArchive::new(file) else { return meta };
        (read_entry(&mut archive, "pack.mcmeta"), read_entry(&mut archive, "pack.png"))
    };
    if let Some(value) = mcmeta.and_then(|m| serde_json::from_slice::<Value>(&m).ok()) {
        if let Some(description) = value.get("pack").and_then(|p| p.get("description")) {
            let text = component_text(description);
            if !text.is_empty() {
                meta.description = Some(text);
            }
        }
    }
    meta.icon_png = png;
    meta
}

fn display_name(file: &str) -> String {
    let base = file.strip_suffix(".disabled").unwrap_or(file);
    let base = [".jar", ".zip"].iter().find_map(|ext| base.strip_suffix(ext)).unwrap_or(base);
    base.to_owned()
}

/// Everything of one kind in an instance. The built-in mod comes first.
pub fn list(paths: &Paths, instance: &Instance, kind: Kind) -> Result<Vec<Item>> {
    let dir = paths.game_dir(&instance.id).join(kind.folder());
    let index = load_index(paths, &instance.id);
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(&dir) else { return Ok(out) };
    for entry in entries.flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        if file.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let is_dir = path.is_dir();
        let enabled = !file.ends_with(".disabled");
        let base = file.strip_suffix(".disabled").unwrap_or(&file);
        let fits = match kind {
            Kind::Mod => base.ends_with(".jar"),
            Kind::ResourcePack | Kind::ShaderPack => is_dir || base.ends_with(".zip"),
        };
        if !fits {
            continue;
        }
        let meta = match kind {
            Kind::Mod => read_mod(&path),
            Kind::ResourcePack => read_pack(&path),
            Kind::ShaderPack => Meta::default(),
        };
        let record = index.get(&index_key(kind, &file));
        let source = if kind == Kind::Mod && bundled::is_bundled_file(&file) {
            "bundled".to_owned()
        } else {
            record.map(|r| r.source.clone()).filter(|s| !s.is_empty()).unwrap_or_else(|| "upload".into())
        };
        let icon = meta
            .icon_png
            .as_deref()
            .and_then(|png| icon::thumbnail_png(png, 64).ok())
            .map(|png| icon::png_data_url(&png));
        out.push(Item {
            name: meta.name.or_else(|| record.and_then(|r| r.title.clone())).unwrap_or_else(|| display_name(&file)),
            file,
            kind,
            enabled,
            version: meta.version,
            description: meta.description,
            authors: meta.authors,
            mod_id: meta.mod_id,
            icon,
            size: if is_dir { fsutil::dir_size(&path) } else { entry.metadata().map(|m| m.len()).unwrap_or(0) },
            is_dir,
            source,
            project_id: record.and_then(|r| r.project_id.clone()),
            icon_url: record.and_then(|r| r.icon_url.clone()),
        });
    }
    out.sort_by(|a, b| {
        (b.source == "bundled").cmp(&(a.source == "bundled")).then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(out)
}

/// Whether an enabled mod with this id is installed.
pub fn has_mod(paths: &Paths, instance: &Instance, mod_id: &str) -> bool {
    let dir = paths.game_dir(&instance.id).join("mods");
    let Ok(entries) = std::fs::read_dir(dir) else { return false };
    entries.flatten().any(|e| {
        let name = e.file_name().to_string_lossy().into_owned();
        name.ends_with(".jar") && read_mod(&e.path()).mod_id.as_deref() == Some(mod_id)
    })
}

fn check_file_name(file: &str) -> Result<()> {
    if file.is_empty() || file.contains(['/', '\\']) || file == "." || file == ".." || file.starts_with('.') {
        return Err(coded("content.invalid", "invalid file name"));
    }
    Ok(())
}

/// Switches a mod or pack on (`x.jar`) or off (`x.jar.disabled`). Returns the new file name.
pub fn set_enabled(paths: &Paths, instance: &Instance, kind: Kind, file: &str, enabled: bool) -> Result<String> {
    check_file_name(file)?;
    if kind == Kind::Mod && bundled::is_bundled_file(file) {
        return Err(coded("content.bundled", "the built-in mod is switched in the instance settings"));
    }
    let dir = paths.game_dir(&instance.id).join(kind.folder());
    let base = file.strip_suffix(".disabled").unwrap_or(file);
    let target = if enabled { base.to_owned() } else { format!("{base}.disabled") };
    if target != file {
        if dir.join(&target).exists() {
            return Err(coded("content.exists", format!("{target} already exists")));
        }
        std::fs::rename(dir.join(file), dir.join(&target))?;
    }
    Ok(target)
}

pub fn remove(paths: &Paths, instance: &Instance, kind: Kind, file: &str) -> Result<()> {
    check_file_name(file)?;
    if kind == Kind::Mod && bundled::is_bundled_file(file) {
        return Err(coded("content.bundled", "the built-in mod is switched in the instance settings"));
    }
    let path = paths.game_dir(&instance.id).join(kind.folder()).join(file);
    if !path.exists() {
        return Err(coded("content.missing", format!("{file} does not exist")));
    }
    fsutil::remove_all(&path)?;
    let mut index = load_index(paths, &instance.id);
    if index.remove(&index_key(kind, file)).is_some() {
        save_index(paths, &instance.id, &index)?;
    }
    Ok(())
}

/// What an uploaded file turned out to be.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    /// The name of the file the user picked.
    pub source: String,
    pub kind: Option<Kind>,
    /// Name in the instance, if it was added.
    pub stored_as: Option<String>,
    pub error: Option<String>,
    pub warning: Option<String>,
}

/// Biggest file accepted as upload.
pub const MAX_IMPORT: u64 = 1024 * 1024 * 1024;

struct Detected {
    kind: Kind,
    warning: Option<&'static str>,
    mod_id: Option<String>,
}

/// Looks inside a file or folder to see what it is (the file extension alone is not trusted).
fn detect(path: &Path, instance: &Instance) -> Result<Detected> {
    if path.is_dir() {
        if path.join("pack.mcmeta").is_file() {
            return Ok(Detected { kind: Kind::ResourcePack, warning: None, mod_id: None });
        }
        if path.join("shaders").is_dir() {
            return Ok(Detected { kind: Kind::ShaderPack, warning: None, mod_id: None });
        }
        return Err(coded("content.unknown", "neither a resource pack nor a shader pack"));
    }
    let size = std::fs::metadata(path)?.len();
    if size > MAX_IMPORT {
        return Err(coded("content.too_large", "file larger than 1 GB"));
    }
    let file = std::fs::File::open(path)?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|_| coded("content.not_archive", "not a .jar or .zip file"))?;
    let names: Vec<String> = archive.file_names().filter_map(|n| n.ok().map(|n| n.into_owned())).collect();
    let has = |n: &str| names.iter().any(|x| x == n);
    if let Some(json) = read_entry(&mut archive, "fabric.mod.json") {
        let meta = fabric_meta(&json).ok_or_else(|| coded("content.broken", "fabric.mod.json unreadable"))?;
        if instance.loader != Loader::Fabric {
            return Err(coded("content.needs_fabric", "Fabric mods need a Fabric instance"));
        }
        let warning = minecraft_dependency(&json)
            .filter(|dep| !dependency_mentions(dep, &instance.game_version))
            .map(|_| "content.other_version");
        return Ok(Detected { kind: Kind::Mod, warning, mod_id: meta.mod_id });
    }
    if has("quilt.mod.json") {
        return Err(coded("content.quilt", "Quilt mods need the Quilt loader"));
    }
    if has("META-INF/mods.toml") || has("META-INF/neoforge.mods.toml") || has("mcmod.info") {
        return Err(coded("content.forge", "Forge/NeoForge mods do not run on Fabric"));
    }
    if has("modrinth.index.json") {
        return Err(coded("content.modpack", "modpacks cannot be added as a file"));
    }
    if has("pack.mcmeta") {
        let assets = names.iter().any(|n| n.starts_with("assets/"));
        let data = names.iter().any(|n| n.starts_with("data/"));
        if data && !assets {
            return Err(coded("content.datapack", "data packs belong into a world"));
        }
        return Ok(Detected { kind: Kind::ResourcePack, warning: None, mod_id: None });
    }
    if names.iter().any(|n| n.starts_with("shaders/") || n.contains("/shaders/")) {
        return Ok(Detected { kind: Kind::ShaderPack, warning: None, mod_id: None });
    }
    Err(coded("content.unknown", "neither a mod, a resource pack nor a shader pack"))
}

/// `depends.minecraft` of a fabric.mod.json, as text.
fn minecraft_dependency(json: &[u8]) -> Option<String> {
    let value: Value = serde_json::from_slice(json).ok()?;
    match value.get("depends")?.get("minecraft")? {
        Value::String(s) => Some(s.clone()),
        Value::Array(list) => Some(list.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" ")),
        _ => None,
    }
}

/// A rough check whether a version range could include `game`: true when it names the same `major.minor`,
/// or is open-ended (`*`, `>=`). Only used to show a warning.
fn dependency_mentions(dependency: &str, game: &str) -> bool {
    if dependency.contains('*') || dependency.contains('>') || dependency.trim().is_empty() {
        return true;
    }
    let minor: String = game.split('.').take(2).collect::<Vec<_>>().join(".");
    dependency
        .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == 'x' || c == 'X'))
        .filter(|part| !part.is_empty())
        .any(|part| part == game || part.starts_with(&format!("{minor}.")) || part == minor)
}

/// Copies files or folders the user picked into the instance, each into the folder its content belongs to.
pub fn import(paths: &Paths, instance: &Instance, sources: &[PathBuf]) -> Vec<ImportResult> {
    let mut index = load_index(paths, &instance.id);
    let results: Vec<ImportResult> = sources
        .iter()
        .map(|source| {
            let name = source.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            match import_one(paths, instance, source, &name) {
                Ok((kind, stored, warning)) => {
                    index.insert(
                        index_key(kind, &stored),
                        Record { source: "upload".into(), added: now_secs(), ..Record::default() },
                    );
                    ImportResult {
                        source: name,
                        kind: Some(kind),
                        stored_as: Some(stored),
                        error: None,
                        warning: warning.map(str::to_owned),
                    }
                }
                Err(e) => ImportResult {
                    source: name,
                    kind: None,
                    stored_as: None,
                    error: Some(e.code().to_owned()),
                    warning: None,
                },
            }
        })
        .collect();
    if let Err(e) = save_index(paths, &instance.id, &index) {
        log::warn!("content index not saved: {e}");
    }
    results
}

fn import_one(
    paths: &Paths,
    instance: &Instance,
    source: &Path,
    name: &str,
) -> Result<(Kind, String, Option<&'static str>)> {
    let meta = std::fs::symlink_metadata(source)?;
    if meta.file_type().is_symlink() {
        return Err(coded("content.unknown", "links are not imported"));
    }
    let detected = detect(source, instance)?;
    if detected.mod_id.as_deref() == Some(bundled::MOD_ID) && instance.bundled_active() {
        return Err(coded("content.already_builtin", "CPVP Essentials is built in"));
    }
    let dir = paths.game_dir(&instance.id).join(detected.kind.folder());
    std::fs::create_dir_all(&dir)?;
    let mut file_name = fsutil::safe_file_name(name);
    match detected.kind {
        Kind::Mod if !file_name.ends_with(".jar") => file_name = format!("{}.jar", display_name(&file_name)),
        Kind::ResourcePack | Kind::ShaderPack if !meta.is_dir() && !file_name.ends_with(".zip") => {
            file_name = format!("{}.zip", display_name(&file_name))
        }
        _ => {}
    }
    if detected.kind == Kind::Mod && bundled::is_bundled_file(&file_name) {
        file_name = format!("uploaded-{file_name}");
    }
    let target = fsutil::unique_path(&dir, &file_name);
    if meta.is_dir() {
        copy_tree(source, &target)?;
    } else {
        let tmp = dir.join(format!(".{}.part", fsutil::random_suffix()));
        if let Err(e) = std::fs::copy(source, &tmp).and_then(|_| std::fs::rename(&tmp, &target)) {
            let _ = std::fs::remove_file(&tmp);
            return Err(e.into());
        }
    }
    let stored = target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok((detected.kind, stored, detected.warning))
}

fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instances::{create, NewInstance};
    use std::io::Write;

    fn zip_file(path: &Path, files: &[(&str, &[u8])]) {
        let mut writer = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for (name, data) in files {
            writer.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap();
    }

    fn png() -> Vec<u8> {
        let mut out = Vec::new();
        image::DynamicImage::new_rgba8(16, 16)
            .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
            .unwrap();
        out
    }

    #[test]
    fn upload_detects_kinds_and_lists_them() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path().join("data"));
        let mut inst = create(
            &paths,
            NewInstance {
                name: "T".into(),
                game_version: "1.21.11".into(),
                loader: Loader::Fabric,
                loader_version: None,
                icon: None,
            },
        )
        .unwrap();
        inst.cpvp_essentials = false;
        let up = dir.path().join("up");
        std::fs::create_dir_all(&up).unwrap();

        let fmj = br#"{"schemaVersion":1,"id":"coolmod","name":"Cool Mod","version":"2.0","authors":["A",{"name":"B"}],"icon":"assets/coolmod/icon.png","depends":{"minecraft":"~1.21.11"}}"#;
        let icon = png();
        // a mod uploaded with a misleading .zip name ends up as .jar in mods/
        zip_file(&up.join("cool.zip"), &[("fabric.mod.json", fmj), ("assets/coolmod/icon.png", &icon)]);
        zip_file(&up.join("old.jar"), &[("fabric.mod.json", br#"{"id":"old","depends":{"minecraft":"1.20.1"}}"#)]);
        zip_file(
            &up.join("Faithful.zip"),
            &[
                (
                    "pack.mcmeta",
                    r#"{"pack":{"pack_format":46,"description":{"text":"§aSchön","extra":[" & clean"]}}}"#.as_bytes(),
                ),
                ("pack.png", &icon),
                ("assets/minecraft/x", b""),
            ],
        );
        zip_file(&up.join("Shaders.zip"), &[("shaders/composite.fsh", b"")]);
        zip_file(&up.join("forge.jar"), &[("META-INF/mods.toml", b"")]);
        zip_file(&up.join("datapack.zip"), &[("pack.mcmeta", b"{}"), ("data/x/y.json", b"")]);
        std::fs::write(up.join("notes.txt"), b"hello").unwrap();
        std::fs::create_dir_all(up.join("Folder Pack")).unwrap();
        std::fs::write(up.join("Folder Pack/pack.mcmeta"), br#"{"pack":{"description":"Folder"}}"#).unwrap();

        let names = [
            "cool.zip",
            "old.jar",
            "Faithful.zip",
            "Shaders.zip",
            "forge.jar",
            "datapack.zip",
            "notes.txt",
            "Folder Pack",
        ];
        let results = import(&paths, &inst, &names.iter().map(|n| up.join(n)).collect::<Vec<_>>());
        let by = |n: &str| results.iter().find(|r| r.source == n).unwrap();
        assert_eq!(by("cool.zip").kind, Some(Kind::Mod));
        assert_eq!(by("cool.zip").stored_as.as_deref(), Some("cool.jar"));
        assert_eq!(by("cool.zip").warning, None);
        assert_eq!(by("old.jar").warning.as_deref(), Some("content.other_version"));
        assert_eq!(by("Faithful.zip").kind, Some(Kind::ResourcePack));
        assert_eq!(by("Shaders.zip").kind, Some(Kind::ShaderPack));
        assert_eq!(by("forge.jar").error.as_deref(), Some("content.forge"));
        assert_eq!(by("datapack.zip").error.as_deref(), Some("content.datapack"));
        assert_eq!(by("notes.txt").error.as_deref(), Some("content.not_archive"));
        assert_eq!(by("Folder Pack").kind, Some(Kind::ResourcePack));

        let mods = list(&paths, &inst, Kind::Mod).unwrap();
        let cool = mods.iter().find(|m| m.file == "cool.jar").unwrap();
        assert_eq!(cool.name, "Cool Mod");
        assert_eq!(cool.authors, ["A", "B"]);
        assert!(cool.icon.as_deref().unwrap().starts_with("data:image/png"));
        assert_eq!(cool.source, "upload");
        assert!(has_mod(&paths, &inst, "coolmod"));

        let packs = list(&paths, &inst, Kind::ResourcePack).unwrap();
        assert_eq!(packs.len(), 2);
        let faithful = packs.iter().find(|p| p.file == "Faithful.zip").unwrap();
        assert_eq!(faithful.description.as_deref(), Some("Schön & clean"));
        assert!(packs.iter().any(|p| p.is_dir && p.description.as_deref() == Some("Folder")));

        // switching off and on, removing
        let off = set_enabled(&paths, &inst, Kind::Mod, "cool.jar", false).unwrap();
        assert_eq!(off, "cool.jar.disabled");
        assert!(!has_mod(&paths, &inst, "coolmod"));
        assert!(!list(&paths, &inst, Kind::Mod).unwrap().iter().find(|m| m.file == off).unwrap().enabled);
        set_enabled(&paths, &inst, Kind::Mod, &off, true).unwrap();
        remove(&paths, &inst, Kind::Mod, "cool.jar").unwrap();
        assert!(list(&paths, &inst, Kind::Mod).unwrap().iter().all(|m| m.file != "cool.jar"));
        assert!(remove(&paths, &inst, Kind::Mod, "../instance.json").is_err());

        // uploading the same name twice keeps both
        let again = import(&paths, &inst, &[up.join("Shaders.zip")]);
        assert_eq!(again[0].stored_as.as_deref(), Some("Shaders (2).zip"));

        // vanilla instances refuse mods
        inst.loader = Loader::Vanilla;
        assert_eq!(import(&paths, &inst, &[up.join("old.jar")])[0].error.as_deref(), Some("content.needs_fabric"));
    }

    #[test]
    fn version_ranges() {
        assert!(dependency_mentions("~1.21.11", "1.21.11"));
        assert!(dependency_mentions(">=1.20", "1.21.11"));
        assert!(dependency_mentions("1.21.x", "1.21.11"));
        assert!(!dependency_mentions("1.20.1", "1.21.11"));
        assert!(!dependency_mentions("~1.20.4", "1.21.11"));
    }

    #[test]
    fn text_components() {
        let v: Value =
            serde_json::from_str(r#"[{"text":"§lA"},"b",{"translate":"c","extra":[{"text":"d"}]}]"#).unwrap();
        assert_eq!(component_text(&v), "Abcd");
    }
}
