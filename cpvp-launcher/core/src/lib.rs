//! The engine of the CPVP Launcher: everything except the window.
//!
//! * [`mojang`], [`fabric`] and [`java`] know where Minecraft, the Fabric loader and the Java runtime come from,
//! * [`download`] fetches files in parallel and checks every byte against its published hash,
//! * [`launch`] turns all of that into a running game, as quickly as possible,
//! * [`auth`] and [`accounts`] sign in with Microsoft and keep tokens in the system keychain only,
//! * [`instances`], [`content`], [`modrinth`], [`icon`] and [`bundled`] manage what is in an instance,
//! * [`privacy`] implements the data subject rights of the GDPR (export, erasure, retention).

pub mod accounts;
pub mod auth;
pub mod bundled;
pub mod content;
pub mod download;
pub mod error;
pub mod essentials;
pub mod fabric;
pub mod fps;
pub mod fsutil;
pub mod hash;
pub mod http;
pub mod icon;
pub mod instances;
pub mod java;
pub mod keychain;
pub mod launch;
pub mod logger;
pub mod modrinth;
pub mod mojang;
pub mod paths;
pub mod play;
pub mod prepare;
pub mod privacy;
pub mod progress;
pub mod redact;
pub mod rules;
pub mod settings;
pub mod skin;

pub use error::{Error, Result};
pub use paths::Paths;

/// Version of the launcher, shown in the UI and sent as part of the User-Agent.
pub const LAUNCHER_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Name passed to the game as `launcher_name` (shown nowhere else).
pub const LAUNCHER_NAME: &str = "CPVP Launcher";

/// Shared state for everything that talks to the network or the disk.
#[derive(Clone)]
pub struct Ctx {
    pub paths: Paths,
    pub http: reqwest::Client,
    /// How many files are downloaded at the same time.
    pub concurrency: usize,
}

impl Ctx {
    pub fn new(paths: Paths) -> Result<Self> {
        Ok(Self { paths, http: http::client()?, concurrency: 32 })
    }
}

/// Seconds since the Unix epoch.
pub fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}
