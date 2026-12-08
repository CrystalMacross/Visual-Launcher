//! The mods built into the launcher: CPVP Essentials (PvP features) and CPVP Boost (performance). Every instance on
//! the supported Minecraft version gets them, always in the version that shipped with this launcher. Each can be
//! switched off per instance.

use std::sync::OnceLock;

use crate::error::Result;
use crate::instances::Instance;
use crate::{fsutil, hash, Paths};

/// The Minecraft version the built-in mods are made for.
pub const GAME_VERSION: &str = "1.21.11";
/// Fabric API on Modrinth: CPVP Essentials needs it.
pub const FABRIC_API_PROJECT: &str = "P7dR8mSH";
pub const FABRIC_API_MOD_ID: &str = "fabric-api";

/// One built-in mod.
pub struct BuiltIn {
    pub name: &'static str,
    pub mod_id: &'static str,
    /// Version of the embedded jar (empty if this build has none).
    pub version: &'static str,
    /// File names are `<prefix>-<version>.jar`.
    prefix: &'static str,
    jar: &'static [u8],
    sha1: OnceLock<String>,
}

pub static ESSENTIALS: BuiltIn = BuiltIn {
    name: "CPVP Essentials",
    mod_id: "cpvpessentials",
    version: env!("CPVP_ESSENTIALS_VERSION"),
    prefix: "cpvp-essentials",
    jar: include_bytes!(concat!(env!("OUT_DIR"), "/cpvp-essentials.jar")),
    sha1: OnceLock::new(),
};

pub static BOOST: BuiltIn = BuiltIn {
    name: "CPVP Boost",
    mod_id: "cpvpboost",
    version: env!("CPVP_BOOST_VERSION"),
    prefix: "cpvp-boost",
    jar: include_bytes!(concat!(env!("OUT_DIR"), "/cpvp-boost.jar")),
    sha1: OnceLock::new(),
};

/// Version of the built-in CPVP Essentials (empty if this build has none).
pub const VERSION: &str = env!("CPVP_ESSENTIALS_VERSION");
pub const MOD_ID: &str = "cpvpessentials";

impl BuiltIn {
    pub fn available(&self) -> bool {
        !self.jar.is_empty() && !self.version.is_empty()
    }

    pub fn file_name(&self) -> String {
        format!("{}-{}.jar", self.prefix, self.version)
    }

    /// Whether a file in the mods folder is a copy of this mod (any version, enabled or not).
    pub fn is_file(&self, name: &str) -> bool {
        let name = name.strip_suffix(".disabled").unwrap_or(name);
        name.strip_prefix(self.prefix).is_some_and(|rest| rest.starts_with('-')) && name.ends_with(".jar")
    }

    fn sha1(&self) -> &str {
        self.sha1.get_or_init(|| hash::sha1(self.jar))
    }

    /// Puts this mod into the mods folder (or takes it out), replacing copies of older versions.
    fn sync(&self, mods: &std::path::Path, instance_id: &str, active: bool) -> Result<()> {
        let wanted = (active && self.available()).then(|| self.file_name());
        for entry in std::fs::read_dir(mods)?.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if self.is_file(&name) && Some(&name) != wanted.as_ref() {
                fsutil::remove_all(&entry.path())?;
            }
        }
        if let Some(name) = wanted {
            let path = mods.join(name);
            let current = std::fs::read(&path).ok();
            if current.as_deref().map(hash::sha1).as_deref() != Some(self.sha1()) {
                fsutil::write_atomic(&path, self.jar)?;
                log::info!("{} {} placed in instance {instance_id}", self.name, self.version);
            }
        }
        Ok(())
    }
}

/// Whether CPVP Essentials is part of this build.
pub fn available() -> bool {
    ESSENTIALS.available()
}

pub fn supports(game_version: &str) -> bool {
    game_version == GAME_VERSION
}

pub fn file_name() -> String {
    ESSENTIALS.file_name()
}

/// Whether a file in the mods folder is a copy of one of the built-in mods.
pub fn is_bundled_file(name: &str) -> bool {
    ESSENTIALS.is_file(name) || BOOST.is_file(name)
}

/// Brings the built-in mods of an instance in line with its switches.
pub fn sync(paths: &Paths, instance: &Instance) -> Result<()> {
    let mods = paths.game_dir(&instance.id).join("mods");
    std::fs::create_dir_all(&mods)?;
    ESSENTIALS.sync(&mods, &instance.id, instance.bundled_active())?;
    BOOST.sync(&mods, &instance.id, instance.boost_active())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instances::Loader;

    #[test]
    fn file_names_are_told_apart() {
        assert!(ESSENTIALS.is_file("cpvp-essentials-1.2.0.jar"));
        assert!(ESSENTIALS.is_file("cpvp-essentials-0.9.0.jar.disabled"));
        assert!(!ESSENTIALS.is_file("cpvp-boost-1.0.0.jar"));
        assert!(!ESSENTIALS.is_file("cpvp-essentialsx-1.0.jar"));
        assert!(BOOST.is_file("cpvp-boost-1.0.0.jar"));
        assert!(!BOOST.is_file("cpvp-boosted.jar"));
        assert!(is_bundled_file("cpvp-boost-1.0.0.jar") && is_bundled_file("cpvp-essentials-1.2.0.jar"));
        assert!(!is_bundled_file("sodium-fabric-0.8.jar"));
    }

    #[test]
    fn sync_places_and_removes_the_mods() {
        if !available() || !BOOST.available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        let mut instance = Instance { id: "test-1".into(), loader: Loader::Fabric, ..Instance::default() };
        let mods = paths.game_dir("test-1").join("mods");
        std::fs::create_dir_all(&mods).unwrap();
        std::fs::write(mods.join("cpvp-essentials-0.9.0.jar"), b"old").unwrap();
        std::fs::write(mods.join("cpvp-boost-0.1.0.jar"), b"old").unwrap();
        std::fs::write(mods.join("sodium.jar"), b"other").unwrap();

        sync(&paths, &instance).unwrap();
        assert!(!mods.join("cpvp-essentials-0.9.0.jar").exists());
        assert!(!mods.join("cpvp-boost-0.1.0.jar").exists());
        assert_eq!(std::fs::read(mods.join(ESSENTIALS.file_name())).unwrap(), ESSENTIALS.jar);
        assert_eq!(std::fs::read(mods.join(BOOST.file_name())).unwrap(), BOOST.jar);
        assert!(mods.join("sodium.jar").exists());

        instance.cpvp_essentials = false;
        sync(&paths, &instance).unwrap();
        assert!(!mods.join(ESSENTIALS.file_name()).exists());
        assert!(mods.join(BOOST.file_name()).exists());

        instance.fps_boost = false;
        sync(&paths, &instance).unwrap();
        assert!(!mods.join(BOOST.file_name()).exists());
        assert!(mods.join("sodium.jar").exists());

        instance.cpvp_essentials = true;
        instance.fps_boost = true;
        instance.game_version = "1.20.1".into();
        sync(&paths, &instance).unwrap();
        assert!(!mods.join(ESSENTIALS.file_name()).exists());
        assert!(!mods.join(BOOST.file_name()).exists());
    }
}
