//! Launcher settings, stored as `settings.json`.

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::{fsutil, Paths};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum GcPreset {
    /// G1 with the vanilla launcher's tuning: good all-round.
    #[default]
    G1,
    /// Generational ZGC: shortest pauses, a bit more memory.
    Zgc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Effects {
    #[default]
    Full,
    Reduced,
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum AfterLaunch {
    /// Keep the launcher open (it stops its animations while the game runs).
    #[default]
    Keep,
    Minimize,
    Close,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// `auto`, `de` or `en`.
    pub language: String,
    /// Default memory for instances in MiB.
    pub memory_mb: u32,
    pub gc: GcPreset,
    /// Use a Java the user installed instead of Mojang's runtime.
    pub java_path: Option<String>,
    /// Extra JVM arguments for all instances.
    pub jvm_args: String,
    pub concurrent_downloads: u32,
    pub effects: Effects,
    pub after_launch: AfterLaunch,
    /// Class data sharing: Java keeps a snapshot of loaded classes, later starts are faster.
    pub fast_start: bool,
    /// Days to keep the launcher's own log files.
    pub log_retention_days: u32,
    /// Azure application (client) ID for Microsoft sign-in. Empty: the one built into this release.
    pub msa_client_id: String,
    pub selected_instance: Option<String>,
    pub selected_account: Option<String>,
    /// The first-start privacy notice was shown.
    pub privacy_notice_seen: bool,
    /// Load project images in the Modrinth library.
    pub modrinth_images: bool,
    /// Windows: run Java on the high-performance graphics card (laptops with two GPUs).
    pub high_performance_gpu: bool,
    /// Windows: start the game with a higher process priority.
    pub game_priority: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "auto".into(),
            memory_mb: default_memory_mb(),
            gc: GcPreset::G1,
            java_path: None,
            jvm_args: String::new(),
            concurrent_downloads: 32,
            effects: Effects::Full,
            after_launch: AfterLaunch::Keep,
            fast_start: true,
            log_retention_days: 14,
            msa_client_id: String::new(),
            selected_instance: None,
            selected_account: None,
            privacy_notice_seen: false,
            modrinth_images: true,
            high_performance_gpu: true,
            game_priority: true,
        }
    }
}

/// The Azure application (client) ID this build was made with: the CPVP Launcher's own app, or
/// `CPVP_MSA_CLIENT_ID` at build time (see `build.rs`).
pub const BUILTIN_CLIENT_ID: &str = env!("CPVP_MSA_CLIENT_ID");

/// Whether `id` looks like an Azure application (client) ID: `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx` (hex).
pub fn is_client_id(id: &str) -> bool {
    let groups: Vec<&str> = id.split('-').collect();
    groups.len() == 5
        && groups
            .iter()
            .zip([8, 4, 4, 4, 12])
            .all(|(g, len)| g.len() == len && g.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Total memory of this computer in MiB.
pub fn total_memory_mb() -> u64 {
    match sysinfo::System::new() {
        Ok(mut system) => {
            system.refresh_memory();
            system.total_memory() / (1024 * 1024)
        }
        Err(_) => 8192,
    }
}

/// A quarter of the memory, between 2 and 6 GiB: enough for modded PvP without starving the system.
pub fn default_memory_mb() -> u32 {
    let quarter = total_memory_mb() / 4;
    (quarter.clamp(2048, 6144) / 256 * 256) as u32
}

impl Settings {
    pub fn load(paths: &Paths) -> Self {
        match fsutil::read_json::<Settings>(&paths.settings_file()) {
            Ok(Some(settings)) => settings.sanitized(),
            Ok(None) => Settings::default(),
            Err(e) => {
                log::warn!("settings unreadable, using defaults: {e}");
                Settings::default()
            }
        }
    }

    pub fn save(&self, paths: &Paths) -> Result<()> {
        fsutil::write_json(&paths.settings_file(), &self.clone().sanitized())
    }

    pub fn sanitized(mut self) -> Self {
        self.memory_mb = self.memory_mb.clamp(512, 65536);
        self.concurrent_downloads = self.concurrent_downloads.clamp(1, 64);
        self.log_retention_days = self.log_retention_days.clamp(1, 365);
        if !matches!(self.language.as_str(), "auto" | "de" | "en") {
            self.language = "auto".into();
        }
        self.msa_client_id = self.msa_client_id.trim().to_owned();
        self.java_path = self.java_path.filter(|p| !p.trim().is_empty());
        self
    }

    /// The client ID used for Microsoft sign-in: the user's own (if it is a valid ID), otherwise the built-in one.
    pub fn client_id(&self) -> Option<String> {
        let id = if is_client_id(&self.msa_client_id) { self.msa_client_id.as_str() } else { BUILTIN_CLIENT_ID };
        (!id.is_empty()).then(|| id.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        assert_eq!(Settings::load(&paths), Settings::default());
        let s = Settings { memory_mb: 10, language: "fr".into(), ..Settings::default() };
        s.save(&paths).unwrap();
        let back = Settings::load(&paths);
        assert_eq!(back.memory_mb, 512);
        assert_eq!(back.language, "auto");
        // unknown and missing fields are fine
        std::fs::write(paths.settings_file(), r#"{"effects":"reduced","somethingNew":1}"#).unwrap();
        assert_eq!(Settings::load(&paths).effects, Effects::Reduced);
        let m = default_memory_mb();
        assert!((2048..=6144).contains(&m));
    }

    #[test]
    fn client_ids() {
        assert!(is_client_id(BUILTIN_CLIENT_ID), "built-in client id {BUILTIN_CLIENT_ID:?}");
        assert!(is_client_id("2f228208-2bba-4b99-8409-e2cbeeb3ef1c"));
        assert!(!is_client_id("2f228208-2bba-4b99-8409-e2cbeeb3ef1"));
        assert!(!is_client_id("2f228208-2bba-4b99-8409-e2cbeeb3ef1c-0"));
        assert!(!is_client_id("zzzzzzzz-2bba-4b99-8409-e2cbeeb3ef1c"));
        assert!(!is_client_id(""));
        // the user's own valid id wins, anything else falls back to the built-in one
        let own = Settings { msa_client_id: "00000000-1111-2222-3333-444444444444".into(), ..Settings::default() };
        assert_eq!(own.client_id().as_deref(), Some("00000000-1111-2222-3333-444444444444"));
        let typo = Settings { msa_client_id: "not an id".into(), ..Settings::default() };
        assert_eq!(typo.client_id().as_deref(), Some(BUILTIN_CLIENT_ID));
        assert_eq!(Settings::default().client_id().as_deref(), Some(BUILTIN_CLIENT_ID));
    }
}
