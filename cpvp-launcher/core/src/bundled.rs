//! CPVP Essentials, built into the launcher: every instance on the supported Minecraft version gets it,
//! always in the version that shipped with this launcher.

use std::sync::OnceLock;

use crate::error::Result;
use crate::instances::Instance;
use crate::{fsutil, hash, Paths};

/// Version of the built-in mod (empty if this build has none).
pub const VERSION: &str = env!("CPVP_ESSENTIALS_VERSION");
/// The Minecraft version the built-in mod is made for.
pub const GAME_VERSION: &str = "1.21.11";
pub const MOD_ID: &str = "cpvpessentials";
/// Fabric API on Modrinth: CPVP Essentials needs it.
pub const FABRIC_API_PROJECT: &str = "P7dR8mSH";
pub const FABRIC_API_MOD_ID: &str = "fabric-api";

static JAR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/cpvp-essentials.jar"));

pub fn available() -> bool {
    !JAR.is_empty() && !VERSION.is_empty()
}

pub fn supports(game_version: &str) -> bool {
    game_version == GAME_VERSION
}

pub fn file_name() -> String {
    format!("cpvp-essentials-{VERSION}.jar")
}

fn jar_sha1() -> &'static str {
    static SHA1: OnceLock<String> = OnceLock::new();
    SHA1.get_or_init(|| hash::sha1(JAR))
}

/// Whether a file in the mods folder is a copy of the built-in mod (any version, enabled or not).
pub fn is_bundled_file(name: &str) -> bool {
    let name = name.strip_suffix(".disabled").unwrap_or(name);
    name.starts_with("cpvp-essentials-") && name.ends_with(".jar")
}

/// Puts the built-in mod into the instance (or takes it out), replacing copies of older versions.
pub fn sync(paths: &Paths, instance: &Instance) -> Result<()> {
    let mods = paths.game_dir(&instance.id).join("mods");
    std::fs::create_dir_all(&mods)?;
    let wanted = instance.bundled_active().then(file_name);
    for entry in std::fs::read_dir(&mods)?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if is_bundled_file(&name) && Some(&name) != wanted.as_ref() {
            fsutil::remove_all(&entry.path())?;
        }
    }
    if let Some(name) = wanted {
        let path = mods.join(name);
        let current = std::fs::read(&path).ok();
        if current.as_deref().map(hash::sha1).as_deref() != Some(jar_sha1()) {
            fsutil::write_atomic(&path, JAR)?;
            log::info!("CPVP Essentials {VERSION} placed in instance {}", instance.id);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instances::Loader;

    #[test]
    fn sync_places_and_removes_the_mod() {
        if !available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        let mut instance = Instance { id: "test-1".into(), loader: Loader::Fabric, ..Instance::default() };
        let mods = paths.game_dir("test-1").join("mods");
        std::fs::create_dir_all(&mods).unwrap();
        std::fs::write(mods.join("cpvp-essentials-0.9.0.jar"), b"old").unwrap();
        std::fs::write(mods.join("sodium.jar"), b"other").unwrap();

        sync(&paths, &instance).unwrap();
        assert!(!mods.join("cpvp-essentials-0.9.0.jar").exists());
        assert_eq!(std::fs::read(mods.join(file_name())).unwrap(), JAR);
        assert!(mods.join("sodium.jar").exists());

        instance.cpvp_essentials = false;
        sync(&paths, &instance).unwrap();
        assert!(!mods.join(file_name()).exists());
        assert!(mods.join("sodium.jar").exists());

        instance.cpvp_essentials = true;
        instance.game_version = "1.20.1".into();
        sync(&paths, &instance).unwrap();
        assert!(!mods.join(file_name()).exists());
    }
}
