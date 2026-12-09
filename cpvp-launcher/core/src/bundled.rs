//! The mods built into the launcher: CPVP Essentials (PvP features) and CPVP Boost (performance), each for
//! Minecraft 1.21.11 and 26.4. Every instance on a supported Minecraft version gets them, always in the version that
//! shipped with this launcher. Each can be switched off per instance.

use std::sync::OnceLock;

use crate::error::Result;
use crate::instances::Instance;
use crate::{fsutil, hash, Paths};

/// The Minecraft version new instances get by default.
pub const GAME_VERSION: &str = "1.21.11";
/// Every Minecraft version the built-in mods exist for, newest first.
pub const GAME_VERSIONS: &[&str] = &["26.4", "1.21.11"];
/// Fabric API on Modrinth: CPVP Essentials needs it.
pub const FABRIC_API_PROJECT: &str = "P7dR8mSH";
pub const FABRIC_API_MOD_ID: &str = "fabric-api";

/// The jar of a built-in mod for one Minecraft version.
pub struct Build {
    pub game_version: &'static str,
    /// Version of the embedded jar (empty if this build of the launcher has none).
    pub version: &'static str,
    jar: &'static [u8],
    sha1: OnceLock<String>,
}

/// One built-in mod.
pub struct BuiltIn {
    pub name: &'static str,
    pub mod_id: &'static str,
    /// File names are `<prefix>-<version>.jar` (1.21.11) or `<prefix>-<version>+<game version>.jar`.
    prefix: &'static str,
    builds: [Build; 2],
}

pub static ESSENTIALS: BuiltIn = BuiltIn {
    name: "CPVP Essentials",
    mod_id: "cpvpessentials",
    prefix: "cpvp-essentials",
    builds: [
        Build {
            game_version: "1.21.11",
            version: env!("CPVP_ESSENTIALS_VERSION"),
            jar: include_bytes!(concat!(env!("OUT_DIR"), "/cpvp-essentials.jar")),
            sha1: OnceLock::new(),
        },
        Build {
            game_version: "26.4",
            version: env!("CPVP_ESSENTIALS_VERSION_26_4"),
            jar: include_bytes!(concat!(env!("OUT_DIR"), "/cpvp-essentials-26.4.jar")),
            sha1: OnceLock::new(),
        },
    ],
};

pub static BOOST: BuiltIn = BuiltIn {
    name: "CPVP Boost",
    mod_id: "cpvpboost",
    prefix: "cpvp-boost",
    builds: [
        Build {
            game_version: "1.21.11",
            version: env!("CPVP_BOOST_VERSION"),
            jar: include_bytes!(concat!(env!("OUT_DIR"), "/cpvp-boost.jar")),
            sha1: OnceLock::new(),
        },
        Build {
            game_version: "26.4",
            version: env!("CPVP_BOOST_VERSION_26_4"),
            jar: include_bytes!(concat!(env!("OUT_DIR"), "/cpvp-boost-26.4.jar")),
            sha1: OnceLock::new(),
        },
    ],
};

/// Version of the built-in CPVP Essentials (empty if this build has none).
pub const VERSION: &str = env!("CPVP_ESSENTIALS_VERSION");
pub const MOD_ID: &str = "cpvpessentials";

impl Build {
    fn available(&self) -> bool {
        !self.jar.is_empty() && !self.version.is_empty()
    }

    fn sha1(&self) -> &str {
        self.sha1.get_or_init(|| hash::sha1(self.jar))
    }
}

impl BuiltIn {
    /// The jar for this Minecraft version, if this launcher has one.
    pub fn build(&self, game_version: &str) -> Option<&Build> {
        self.builds.iter().find(|b| b.game_version == game_version && b.available())
    }

    /// Whether this launcher has the mod for at least one Minecraft version.
    pub fn available(&self) -> bool {
        self.builds.iter().any(Build::available)
    }

    /// Version of the mod (the same for every Minecraft version), empty if this launcher has none.
    pub fn version(&self) -> &'static str {
        self.builds.iter().find(|b| b.available()).map_or("", |b| b.version)
    }

    /// Minecraft versions this launcher has the mod for.
    pub fn game_versions(&self) -> Vec<&'static str> {
        self.builds.iter().filter(|b| b.available()).map(|b| b.game_version).collect()
    }

    pub fn file_name(&self, build: &Build) -> String {
        if build.game_version == GAME_VERSION {
            format!("{}-{}.jar", self.prefix, build.version)
        } else {
            format!("{}-{}+{}.jar", self.prefix, build.version, build.game_version)
        }
    }

    /// Whether a file in the mods folder is a copy of this mod (any version, enabled or not).
    pub fn is_file(&self, name: &str) -> bool {
        let name = name.strip_suffix(".disabled").unwrap_or(name);
        name.strip_prefix(self.prefix).is_some_and(|rest| rest.starts_with('-')) && name.ends_with(".jar")
    }

    /// Puts this mod into the mods folder (or takes it out), replacing copies of older versions.
    fn sync(&self, mods: &std::path::Path, instance: &Instance, active: bool) -> Result<()> {
        let build = if active { self.build(&instance.game_version) } else { None };
        let wanted = build.map(|b| self.file_name(b));
        for entry in std::fs::read_dir(mods)?.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if self.is_file(&name) && Some(&name) != wanted.as_ref() {
                fsutil::remove_all(&entry.path())?;
            }
        }
        if let (Some(build), Some(name)) = (build, wanted) {
            let path = mods.join(name);
            let current = std::fs::read(&path).ok();
            if current.as_deref().map(hash::sha1).as_deref() != Some(build.sha1()) {
                fsutil::write_atomic(&path, build.jar)?;
                log::info!(
                    "{} {} for Minecraft {} placed in instance {}",
                    self.name,
                    build.version,
                    build.game_version,
                    instance.id
                );
            }
        }
        Ok(())
    }
}

/// Whether CPVP Essentials is part of this build.
pub fn available() -> bool {
    ESSENTIALS.available()
}

/// Whether the built-in mods exist for this Minecraft version.
pub fn supports(game_version: &str) -> bool {
    GAME_VERSIONS.contains(&game_version)
}

/// Whether a file in the mods folder is a copy of one of the built-in mods.
pub fn is_bundled_file(name: &str) -> bool {
    ESSENTIALS.is_file(name) || BOOST.is_file(name)
}

/// Brings the built-in mods of an instance in line with its switches.
pub fn sync(paths: &Paths, instance: &Instance) -> Result<()> {
    let mods = paths.game_dir(&instance.id).join("mods");
    std::fs::create_dir_all(&mods)?;
    ESSENTIALS.sync(&mods, instance, instance.bundled_active())?;
    BOOST.sync(&mods, instance, instance.boost_active())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instances::Loader;

    #[test]
    fn file_names_are_told_apart() {
        assert!(ESSENTIALS.is_file("cpvp-essentials-1.2.0.jar"));
        assert!(ESSENTIALS.is_file("cpvp-essentials-1.2.0+26.4.jar"));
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
        if ESSENTIALS.build("1.21.11").is_none() || BOOST.build("1.21.11").is_none() {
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
        let ess = ESSENTIALS.build("1.21.11").unwrap();
        let boost = BOOST.build("1.21.11").unwrap();
        assert_eq!(std::fs::read(mods.join(ESSENTIALS.file_name(ess))).unwrap(), ess.jar);
        assert_eq!(std::fs::read(mods.join(BOOST.file_name(boost))).unwrap(), boost.jar);
        assert!(mods.join("sodium.jar").exists());

        instance.cpvp_essentials = false;
        sync(&paths, &instance).unwrap();
        assert!(!mods.join(ESSENTIALS.file_name(ess)).exists());
        assert!(mods.join(BOOST.file_name(boost)).exists());

        instance.fps_boost = false;
        sync(&paths, &instance).unwrap();
        assert!(!mods.join(BOOST.file_name(boost)).exists());
        assert!(mods.join("sodium.jar").exists());

        instance.cpvp_essentials = true;
        instance.fps_boost = true;
        // another supported version: the jars are swapped for the ones made for it
        if let (Some(ess26), Some(boost26)) = (ESSENTIALS.build("26.4"), BOOST.build("26.4")) {
            instance.game_version = "26.4".into();
            sync(&paths, &instance).unwrap();
            assert!(!mods.join(ESSENTIALS.file_name(ess)).exists());
            assert_eq!(std::fs::read(mods.join(ESSENTIALS.file_name(ess26))).unwrap(), ess26.jar);
            assert_eq!(std::fs::read(mods.join(BOOST.file_name(boost26))).unwrap(), boost26.jar);
            assert!(ESSENTIALS.file_name(ess26).ends_with("+26.4.jar"));
        }

        instance.game_version = "1.20.1".into();
        sync(&paths, &instance).unwrap();
        let left: Vec<_> = std::fs::read_dir(&mods).unwrap().flatten().map(|e| e.file_name()).collect();
        assert!(left.iter().all(|n| !is_bundled_file(&n.to_string_lossy())), "{left:?}");
    }
}
