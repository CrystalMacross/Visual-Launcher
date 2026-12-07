use std::path::{Path, PathBuf};

use crate::error::{coded, Result};

/// Where the launcher keeps its files. Everything lives below one folder, so deleting it removes all traces.
#[derive(Clone, Debug)]
pub struct Paths {
    root: PathBuf,
}

impl Paths {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// `CPVP_LAUNCHER_HOME` if set, otherwise the platform's data folder:
    /// `%APPDATA%\CPVP Launcher`, `~/Library/Application Support/CPVP Launcher` or `~/.local/share/cpvp-launcher`.
    pub fn detect() -> Result<Self> {
        if let Some(home) = std::env::var_os("CPVP_LAUNCHER_HOME") {
            return Ok(Self::new(PathBuf::from(home)));
        }
        let base = dirs::data_dir().ok_or_else(|| coded("io.no_data_dir", "no data folder on this system"))?;
        let name = if cfg!(any(windows, target_os = "macos")) { "CPVP Launcher" } else { "cpvp-launcher" };
        Ok(Self::new(base.join(name)))
    }

    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn meta(&self) -> PathBuf {
        self.root.join("meta")
    }
    pub fn libraries(&self) -> PathBuf {
        self.root.join("libraries")
    }
    pub fn versions(&self) -> PathBuf {
        self.root.join("versions")
    }
    pub fn client_jar(&self, version: &str) -> PathBuf {
        self.versions().join(version).join(format!("{version}.jar"))
    }
    pub fn assets(&self) -> PathBuf {
        self.root.join("assets")
    }
    pub fn runtimes(&self) -> PathBuf {
        self.root.join("runtimes")
    }
    pub fn natives(&self, version: &str) -> PathBuf {
        self.root.join("natives").join(version)
    }
    pub fn instances(&self) -> PathBuf {
        self.root.join("instances")
    }
    pub fn instance(&self, id: &str) -> PathBuf {
        self.instances().join(id)
    }
    /// The `.minecraft` folder of an instance (mods, resource packs, worlds, options).
    pub fn game_dir(&self, id: &str) -> PathBuf {
        self.instance(id).join("minecraft")
    }
    pub fn cache(&self) -> PathBuf {
        self.root.join("cache")
    }
    pub fn logs(&self) -> PathBuf {
        self.root.join("logs")
    }
    /// Short-lived files (download parts, launch argument files). Cleared on every start.
    pub fn tmp(&self) -> PathBuf {
        self.root.join("tmp")
    }
    pub fn settings_file(&self) -> PathBuf {
        self.root.join("settings.json")
    }
    pub fn accounts_file(&self) -> PathBuf {
        self.root.join("accounts.json")
    }
}
