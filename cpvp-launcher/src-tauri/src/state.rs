use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, RwLock};

use cpvp_core::accounts::Accounts;
use cpvp_core::launch::{OutputLine, RunningGame};
use cpvp_core::progress::Cancel;
use cpvp_core::settings::Settings;
use cpvp_core::{instances, keychain, logger, privacy, Ctx, Paths};

/// Lines of game output kept per instance for the console view.
pub const LOG_LINES: usize = 4000;

pub struct Running {
    pub game: Arc<RunningGame>,
}

pub struct AppState {
    pub ctx: Ctx,
    pub settings: RwLock<Settings>,
    pub accounts: Accounts,
    pub running: Mutex<HashMap<String, Running>>,
    pub logs: Mutex<HashMap<String, VecDeque<OutputLine>>>,
    /// Cancellable tasks (preparing a start, signing in), by id.
    pub tasks: Mutex<HashMap<String, Cancel>>,
    /// One preparation per instance at a time.
    pub prep_locks: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
}

impl AppState {
    pub fn init() -> Result<Self, Box<dyn std::error::Error>> {
        let paths = Paths::detect()?;
        std::fs::create_dir_all(paths.root())?;
        logger::init(&paths, cfg!(debug_assertions));
        log::info!("CPVP Launcher {} starting", cpvp_core::LAUNCHER_VERSION);
        let settings = Settings::load(&paths);
        let removed = privacy::cleanup(&paths, settings.log_retention_days);
        if removed > 0 {
            log::info!("deleted {removed} old log files");
        }
        let mut ctx = Ctx::new(paths.clone())?;
        ctx.concurrency = settings.concurrent_downloads as usize;
        let accounts = Accounts::load(paths.clone(), keychain::open("CPVP Launcher"));

        // First start: one ready-made instance with CPVP Essentials.
        let mut settings = settings;
        if instances::list(&paths).is_empty() {
            let instance = instances::create(
                &paths,
                instances::NewInstance {
                    name: "CPVP".into(),
                    game_version: cpvp_core::bundled::GAME_VERSION.into(),
                    loader: instances::Loader::Fabric,
                    loader_version: None,
                    icon: Some("crystal".into()),
                },
            )?;
            settings.selected_instance = Some(instance.id);
            settings.save(&paths)?;
        }
        Ok(Self {
            ctx,
            settings: RwLock::new(settings),
            accounts,
            running: Mutex::new(HashMap::new()),
            logs: Mutex::new(HashMap::new()),
            tasks: Mutex::new(HashMap::new()),
            prep_locks: Mutex::new(HashMap::new()),
        })
    }

    pub fn settings(&self) -> Settings {
        self.settings.read().unwrap().clone()
    }

    pub fn prep_lock(&self, id: &str) -> Arc<tokio::sync::Mutex<()>> {
        self.prep_locks.lock().unwrap().entry(id.to_owned()).or_default().clone()
    }

    pub fn is_running(&self, id: &str) -> bool {
        self.running.lock().unwrap().get(id).is_some_and(|r| r.game.exited().is_none())
    }
}
