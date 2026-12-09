//! End-to-end check without the window: installs Minecraft with Fabric and the built-in mod into a throwaway
//! folder and starts the game with a test identity (no Microsoft account, so no multiplayer).
//!
//! ```text
//! CPVP_LAUNCHER_HOME=/tmp/cpvp-smoke cargo run --release --example smoke -- [--game 26.4] [--fabric-api <jar>] [--seconds 60] [--strict]
//! ```
//!
//! Prints the time from "Play" to the Java process and to the title screen. Run it twice: the second start
//! takes the cached path. Fails (exit code 1) when the token showed up in the output, when the argument file
//! was still there while the game ran, or when Fabric did not start; with `--strict` also when the title screen
//! was not reached or CPVP Essentials did not load (needs OpenGL, e.g. Mesa under Xvfb).

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpvp_core::instances::{self, Loader, NewInstance};
use cpvp_core::launch::{LaunchAuth, OutputLine};
use cpvp_core::progress::{Cancel, Progress, Reporter};
use cpvp_core::settings::Settings;
use cpvp_core::{bundled, logger, play, Ctx, Paths};
use zeroize::Zeroizing;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seconds: u64 = arg("--seconds").and_then(|s| s.parse().ok()).unwrap_or(90);
    let game = arg("--game").unwrap_or_else(|| bundled::GAME_VERSION.to_owned());
    let instance_name = format!("Smoke {game}");

    let paths = Paths::detect()?;
    logger::init(&paths, true);
    let ctx = Ctx::new(paths.clone())?;
    let settings = Settings::default();

    let mut instance = match instances::list(&paths).into_iter().find(|i| i.name == instance_name) {
        Some(instance) => instance,
        None => instances::create(
            &paths,
            NewInstance {
                name: instance_name.clone(),
                game_version: game.clone(),
                loader: Loader::Fabric,
                loader_version: None,
                icon: None,
            },
        )?,
    };
    if let Some(jar) = arg("--fabric-api") {
        let mods = paths.game_dir(&instance.id).join("mods");
        std::fs::create_dir_all(&mods)?;
        let target = mods.join("fabric-api.jar");
        if !target.exists() {
            std::fs::copy(jar, target)?;
        }
    }

    let progress = Arc::new(|p: &Progress| {
        eprintln!(
            "[smoke] {:?} {}/{} files {}/{} MB",
            p.stage,
            p.done,
            p.total,
            p.bytes / 1_000_000,
            p.bytes_total / 1_000_000
        );
    });
    let reporter = Reporter::new(instance.id.clone(), Some(progress));
    let auth = LaunchAuth {
        name: "CPVPTester".into(),
        uuid: "5f8d7e1b2c3a49e6a1b2c3d4e5f60718".into(),
        access_token: Zeroizing::new("smoke-test-token-not-a-real-one".into()),
    };

    let clicked = Instant::now();
    let title_at: Arc<Mutex<Option<Duration>>> = Arc::default();
    let mod_loaded = Arc::new(Mutex::new(false));
    let fabric_started = Arc::new(Mutex::new(false));
    let boost_loaded = Arc::new(Mutex::new(false));
    let leaked = Arc::new(Mutex::new(false));
    let on_output = {
        let title_at = title_at.clone();
        let mod_loaded = mod_loaded.clone();
        let leaked = leaked.clone();
        let fabric_started = fabric_started.clone();
        let boost_loaded = boost_loaded.clone();
        Arc::new(move |line: OutputLine| {
            if line.line.contains("CPVP Boost active") {
                *boost_loaded.lock().unwrap() = true;
            }
            if line.line.contains("Loading Minecraft") && line.line.contains("Fabric Loader") {
                *fabric_started.lock().unwrap() = true;
            }
            if line.line.contains("smoke-test-token") {
                *leaked.lock().unwrap() = true;
            }
            if line.line.contains("CPVP Essentials") && line.line.contains("loaded") {
                *mod_loaded.lock().unwrap() = true;
            }
            if line.line.contains("Sound engine started")
                || line.line.contains("Created: 1024x")
                || line.line.contains("OpenAL initialized")
            {
                title_at.lock().unwrap().get_or_insert(clicked.elapsed());
            }
            println!("{}{}", if line.error { "! " } else { "  " }, line.line);
        })
    };
    let started = play::play(&ctx, &settings, &mut instance, auth, &reporter, &Cancel::new(), on_output).await?;
    eprintln!("[smoke] java running after {} ms (cached path: {})", started.startup_ms, started.fast_path);
    let argfiles = || std::fs::read_dir(paths.tmp()).map(|d| d.count()).unwrap_or(0);

    let deadline = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < deadline && started.game.exited().is_none() {
        if title_at.lock().unwrap().is_some() {
            tokio::time::sleep(Duration::from_secs(8)).await;
            break;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    if let Ok(shot) = std::env::var("SMOKE_SCREENSHOT") {
        let _ = std::process::Command::new("import").args(["-window", "root", &shot]).status();
    }
    let argfiles_left = argfiles();
    // Ask the game to quit (like closing the window) so that Java can write its class data sharing archive.
    #[cfg(unix)]
    if let Some(pid) = started.game.pid {
        let _ = std::process::Command::new("kill").args(["-TERM", &pid.to_string()]).status();
        let _ = tokio::time::timeout(Duration::from_secs(30), started.game.wait()).await;
    }
    started.game.kill();
    let exit = started.game.wait().await;
    eprintln!(
        "[smoke] RESULT startup_ms={} fast_path={} title_after={:?} mod_loaded={} token_in_output={} argfiles_left_while_running={} exit={:?}",
        started.startup_ms,
        started.fast_path,
        title_at.lock().unwrap().map(|d| d.as_millis()),
        mod_loaded.lock().unwrap(),
        leaked.lock().unwrap(),
        argfiles_left,
        exit
    );
    let strict = args.iter().any(|a| a == "--strict");
    let mut failures = Vec::new();
    if *leaked.lock().unwrap() {
        failures.push("the access token appeared in the game output");
    }
    if argfiles_left > 0 {
        failures.push("the argument file with the token was still on disk while the game ran");
    }
    if !*fabric_started.lock().unwrap() {
        failures.push("Fabric did not start");
    }
    if strict && title_at.lock().unwrap().is_none() {
        failures.push("the title screen was not reached");
    }
    if strict && bundled::ESSENTIALS.build(&game).is_some() && !*mod_loaded.lock().unwrap() {
        failures.push("CPVP Essentials did not load");
    }
    let boost = *boost_loaded.lock().unwrap();
    eprintln!("[smoke] CPVP Boost active: {boost}");
    if strict && bundled::BOOST.build(&game).is_some() && !boost {
        failures.push("CPVP Boost did not load");
    }
    if failures.is_empty() {
        eprintln!("[smoke] OK");
        Ok(())
    } else {
        for f in &failures {
            eprintln!("[smoke] FAILED: {f}");
        }
        std::process::exit(1);
    }
}
