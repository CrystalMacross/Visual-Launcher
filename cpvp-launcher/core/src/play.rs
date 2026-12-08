//! Pressing "Play": everything between the button and the running game.

use std::sync::Arc;
use std::time::Instant;

use crate::error::{coded, Result};
use crate::instances::{self, Instance, Loader};
use crate::java::{self, JavaInstall};
use crate::launch::{self, LaunchAuth, LaunchOptions, LaunchPlan, OutputFn, RunningGame};
use crate::prepare::{self, Prepared};
use crate::progress::{Cancel, Reporter, Stage};
use crate::rules::Environment;
use crate::settings::Settings;
use crate::{bundled, content, fabric, fps, modrinth, mojang, Ctx};

pub struct Started {
    pub game: RunningGame,
    /// Milliseconds from the button to the running Java process.
    pub startup_ms: u128,
    /// Whether everything came from the cache (no network, no hashing).
    pub fast_path: bool,
}

/// Pins the Fabric loader version of an instance the first time it is needed.
pub async fn ensure_loader(ctx: &Ctx, instance: &mut Instance) -> Result<Option<String>> {
    if instance.loader != Loader::Fabric {
        return Ok(None);
    }
    if let Some(version) = &instance.loader_version {
        return Ok(Some(version.clone()));
    }
    let version = fabric::latest_loader(ctx, &instance.game_version).await?;
    instance.loader_version = Some(version.clone());
    instances::save(&ctx.paths, instance)?;
    Ok(Some(version))
}

/// The built-in mods and the Fabric API that CPVP Essentials needs.
pub async fn ensure_mods(ctx: &Ctx, instance: &Instance, reporter: &Arc<Reporter>, cancel: &Cancel) -> Result<()> {
    if instance.loader != Loader::Fabric {
        return Ok(());
    }
    bundled::sync(&ctx.paths, instance)?;
    if instance.bundled_active() && !content::has_mod(&ctx.paths, instance, bundled::FABRIC_API_MOD_ID) {
        modrinth::install(ctx, instance, bundled::FABRIC_API_PROJECT, None, reporter, cancel).await?;
    }
    Ok(())
}

pub async fn java_for(
    ctx: &Ctx,
    settings: &Settings,
    prepared: &Prepared,
    reporter: &Arc<Reporter>,
    cancel: &Cancel,
) -> Result<JavaInstall> {
    if let Some(path) = &settings.java_path {
        let java = java::custom(std::path::Path::new(path))?;
        if java.major != 0 && java.major < prepared.java_major {
            return Err(coded(
                "java.too_old",
                format!("Minecraft {} needs Java {}", prepared.game_version, prepared.java_major),
            ));
        }
        return Ok(java);
    }
    match java::installed(&ctx.paths, &prepared.java_component, prepared.java_major) {
        Some(java) => Ok(java),
        None => java::ensure(ctx, &prepared.java_component, prepared.java_major, reporter, cancel).await,
    }
}

pub fn options(settings: &Settings, instance: &Instance) -> LaunchOptions {
    let mut extra = launch::split_args(&settings.jvm_args);
    extra.extend(launch::split_args(instance.jvm_args.as_deref().unwrap_or("")));
    LaunchOptions {
        memory_mb: instance.memory_mb.unwrap_or(settings.memory_mb),
        gc: instance.gc.unwrap_or(settings.gc),
        extra_jvm_args: extra,
        resolution: instance.width.zip(instance.height),
        join_server: instance.join_server.clone(),
        fast_start: settings.fast_start,
        high_priority: settings.game_priority,
    }
}

pub async fn play(
    ctx: &Ctx,
    settings: &Settings,
    instance: &mut Instance,
    auth: LaunchAuth,
    reporter: &Arc<Reporter>,
    cancel: &Cancel,
    on_output: OutputFn,
) -> Result<Started> {
    let clicked = Instant::now();
    let loader = ensure_loader(ctx, instance).await?;
    ensure_mods(ctx, instance, reporter, cancel).await?;
    cancel.check()?;

    let key = prepare::key(&instance.game_version, loader.as_deref());
    let quick = prepare::quick(&ctx.paths, &key);
    let fast_path = quick.is_some();
    let prepared = match quick {
        Some(prepared) => prepared,
        None => prepare::prepare(ctx, &instance.game_version, loader.as_deref(), reporter, cancel).await?,
    };
    let java = java_for(ctx, settings, &prepared, reporter, cancel).await?;
    if settings.fast_start && settings.java_path.is_none() {
        if fast_path {
            // never slow down a quick start: build the archive next to the running game
            let java = java.clone();
            tokio::spawn(async move { java::ensure_cds_base(&java).await });
        } else {
            java::ensure_cds_base(&java).await;
        }
    }
    cancel.check()?;

    let game_dir = ctx.paths.game_dir(&instance.id);
    if prepared.legacy_assets {
        if let Some(index_ref) = &prepared.version.asset_index {
            let index = mojang::asset_index(ctx, index_ref).await?;
            mojang::materialize_legacy_assets(&ctx.paths, &index_ref.id, &index, &game_dir)?;
        }
    }

    if settings.high_performance_gpu {
        if let Err(e) = fps::prefer_high_performance_gpu(&java.java) {
            log::warn!("could not ask Windows for the fast graphics card: {e}");
        }
    }
    reporter.stage(Stage::Starting, 0, 0);
    let plan = LaunchPlan {
        paths: &ctx.paths,
        version: &prepared.version,
        classpath: &prepared.classpath,
        natives_dir: &prepared.natives_dir,
        asset_index: &prepared.asset_index,
        game_dir: &game_dir,
        java: &java,
    };
    let command = launch::build_command(&plan, &auth, &options(settings, instance), &Environment::current())?;
    let game = launch::start(&ctx.paths, command, on_output)?;
    let startup_ms = clicked.elapsed().as_millis();
    log::info!("{} started in {startup_ms} ms ({})", instance.id, if fast_path { "cached" } else { "checked" });
    reporter.stage(Stage::Running, 0, 0);
    Ok(Started { game, startup_ms, fast_path })
}

/// A full check in the background (once a day): repairs missing files and picks up updated libraries and
/// Java runtimes, so that pressing Play can take the quick path.
pub async fn background_check(ctx: &Ctx, settings: &Settings, instance: &Instance) -> Result<()> {
    let mut instance = instance.clone();
    let loader = ensure_loader(ctx, &mut instance).await?;
    let key = prepare::key(&instance.game_version, loader.as_deref());
    if !prepare::needs_recheck(&ctx.paths, &key) {
        return Ok(());
    }
    let reporter = Reporter::silent();
    let cancel = Cancel::new();
    let prepared = prepare::prepare(ctx, &instance.game_version, loader.as_deref(), &reporter, &cancel).await?;
    if settings.java_path.is_none() {
        let java = java::ensure(ctx, &prepared.java_component, prepared.java_major, &reporter, &cancel).await?;
        if settings.fast_start {
            java::ensure_cds_base(&java).await;
        }
    }
    Ok(())
}
