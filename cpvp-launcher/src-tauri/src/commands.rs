//! Everything the UI can ask for. Each command returns either data or `{ code, message }`.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cpvp_core::accounts::Account;
use cpvp_core::auth::{self, AuthStep};
use cpvp_core::content::{self, ImportResult, Item, Kind};
use cpvp_core::error::{coded, ErrorInfo};
use cpvp_core::instances::{self, Instance, NewInstance};
use cpvp_core::launch::{ExitInfo, OutputLine};
use cpvp_core::modrinth::{self, Installed, Project, SearchQuery, SearchResponse, Version};
use cpvp_core::privacy::{self, EraseScope, Overview};
use cpvp_core::progress::{Cancel, Progress, Reporter};
use cpvp_core::settings::{AfterLaunch, Settings};
use cpvp_core::{bundled, fabric, icon, java, mojang, now_secs, play, prepare, settings, skin, Ctx};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::state::{AppState, Running, LOG_LINES};

type Res<T> = Result<T, ErrorInfo>;

fn info(e: cpvp_core::Error) -> ErrorInfo {
    e.info()
}

/// Runs file work off the async threads.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> cpvp_core::Result<T> + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| coded("internal", e.to_string()).info())?.map_err(info)
}

fn ctx(state: &AppState) -> Ctx {
    let mut ctx = state.ctx.clone();
    ctx.concurrency = state.settings().concurrent_downloads as usize;
    ctx
}

fn progress_sink(app: &AppHandle) -> cpvp_core::progress::ProgressFn {
    let app = app.clone();
    Arc::new(move |p: &Progress| {
        let _ = app.emit("progress", p);
    })
}

// ---- app & settings ---------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: &'static str,
    os: &'static str,
    arch: &'static str,
    bundled_version: &'static str,
    boost_version: &'static str,
    bundled_game_version: &'static str,
    /// Every Minecraft version the built-in mods exist for in this build.
    bundled_game_versions: Vec<&'static str>,
    keychain_persistent: bool,
    client_id_configured: bool,
    client_id_builtin: bool,
    data_dir: String,
    total_memory_mb: u64,
    default_memory_mb: u32,
    java_supported: bool,
}

#[tauri::command]
pub async fn app_info(state: State<'_, AppState>) -> Res<AppInfo> {
    Ok(AppInfo {
        version: cpvp_core::LAUNCHER_VERSION,
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        bundled_version: bundled::VERSION,
        boost_version: bundled::BOOST.version(),
        bundled_game_version: bundled::GAME_VERSION,
        bundled_game_versions: bundled::ESSENTIALS.game_versions(),
        keychain_persistent: state.accounts.store().persistent(),
        client_id_configured: state.settings().client_id().is_some(),
        client_id_builtin: !settings::BUILTIN_CLIENT_ID.is_empty(),
        data_dir: state.ctx.paths.root().display().to_string(),
        total_memory_mb: settings::total_memory_mb(),
        default_memory_mb: settings::default_memory_mb(),
        java_supported: java::platform().is_some(),
    })
}

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Res<Settings> {
    Ok(state.settings())
}

#[tauri::command]
pub async fn save_settings(state: State<'_, AppState>, settings: Settings) -> Res<Settings> {
    let settings = settings.sanitized();
    settings.save(&state.ctx.paths).map_err(info)?;
    let retention = settings.log_retention_days;
    *state.settings.write().unwrap() = settings.clone();
    privacy::cleanup(&state.ctx.paths, retention);
    Ok(settings)
}

// ---- accounts ---------------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountView {
    uuid: String,
    name: String,
    skin_url: Option<String>,
    selected: bool,
    signed_in: bool,
}

fn account_view(state: &AppState, account: Account, selected: Option<&str>) -> AccountView {
    AccountView {
        signed_in: state.accounts.has_tokens(&account.uuid),
        selected: selected == Some(account.uuid.as_str()),
        uuid: account.uuid,
        name: account.name,
        skin_url: account.skin_url,
    }
}

fn selected_account(state: &AppState) -> Option<String> {
    let list = state.accounts.list();
    let selected = state.settings().selected_account;
    selected.filter(|s| list.iter().any(|a| &a.uuid == s)).or_else(|| list.first().map(|a| a.uuid.clone()))
}

#[tauri::command]
pub async fn list_accounts(state: State<'_, AppState>) -> Res<Vec<AccountView>> {
    let selected = selected_account(&state);
    Ok(state.accounts.list().into_iter().map(|a| account_view(&state, a, selected.as_deref())).collect())
}

#[tauri::command]
pub async fn login(app: AppHandle, state: State<'_, AppState>) -> Res<AccountView> {
    let client_id = state
        .settings()
        .client_id()
        .ok_or_else(|| coded("auth.no_client_id", "no Microsoft app id configured").info())?;
    let cancel = Cancel::new();
    if let Some(old) = state.tasks.lock().unwrap().insert("login".into(), cancel.clone()) {
        old.cancel();
    }
    let opener = app.clone();
    let open = move |url: &str| -> cpvp_core::Result<()> {
        opener.opener().open_url(url, None::<&str>).map_err(|e| coded("auth.browser", e.to_string()))
    };
    let step_app = app.clone();
    let on_step = move |step: AuthStep| {
        let _ = step_app.emit("auth-step", step);
    };
    let result = auth::login(&state.ctx.http, &client_id, &open, &on_step, &cancel).await;
    state.tasks.lock().unwrap().remove("login");
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    let session = result.map_err(info)?;
    let account = state.accounts.add(&session).map_err(info)?;
    {
        let mut settings = state.settings.write().unwrap();
        settings.selected_account = Some(account.uuid.clone());
        settings.save(&state.ctx.paths).map_err(info)?;
    }
    log::info!("signed in as {}", account.name);
    let uuid = account.uuid.clone();
    Ok(account_view(&state, account, Some(&uuid)))
}

#[tauri::command]
pub async fn cancel_login(state: State<'_, AppState>) -> Res<()> {
    if let Some(cancel) = state.tasks.lock().unwrap().remove("login") {
        cancel.cancel();
    }
    Ok(())
}

#[tauri::command]
pub async fn logout(state: State<'_, AppState>, uuid: String) -> Res<()> {
    state.accounts.remove(&uuid).map_err(info)?;
    let mut settings = state.settings.write().unwrap();
    if settings.selected_account.as_deref() == Some(uuid.as_str()) {
        settings.selected_account = state.accounts.list().first().map(|a| a.uuid.clone());
        settings.save(&state.ctx.paths).map_err(info)?;
    }
    Ok(())
}

#[tauri::command]
pub async fn select_account(state: State<'_, AppState>, uuid: String) -> Res<()> {
    if state.accounts.get(&uuid).is_none() {
        return Err(coded("auth.relogin", "unknown account").info());
    }
    let mut settings = state.settings.write().unwrap();
    settings.selected_account = Some(uuid);
    settings.save(&state.ctx.paths).map_err(info)
}

#[tauri::command]
pub async fn account_avatar(state: State<'_, AppState>, uuid: String) -> Res<Option<String>> {
    let Some(account) = state.accounts.get(&uuid) else { return Ok(None) };
    let Some(url) = account.skin_url else { return Ok(None) };
    Ok(skin::avatar(&state.ctx, &account.uuid, &url).await.ok())
}

// ---- versions ---------------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameVersionView {
    id: String,
    kind: String,
    release_time: String,
    fabric: bool,
}

#[tauri::command]
pub async fn game_versions(state: State<'_, AppState>, snapshots: bool) -> Res<Vec<GameVersionView>> {
    let manifest = mojang::manifest(&state.ctx, Duration::from_secs(3600)).await.map_err(info)?;
    let fabric: std::collections::HashSet<String> =
        fabric::game_versions(&state.ctx).await.map(|v| v.into_iter().map(|g| g.version).collect()).unwrap_or_default();
    Ok(manifest
        .versions
        .into_iter()
        .filter(|v| v.kind == "release" || (snapshots && v.kind == "snapshot"))
        .map(|v| GameVersionView {
            fabric: fabric.contains(&v.id),
            id: v.id,
            kind: v.kind,
            release_time: v.release_time,
        })
        .collect())
}

#[tauri::command]
pub async fn loader_versions(state: State<'_, AppState>, game: String) -> Res<Vec<fabric::LoaderVersion>> {
    fabric::loader_versions(&state.ctx, &game).await.map_err(info)
}

// ---- instances --------------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceView {
    #[serde(flatten)]
    instance: Instance,
    icon_data: Option<String>,
    running: bool,
    supports_bundled: bool,
    bundled_active: bool,
    /// CPVP Boost is part of this build and the instance can run it.
    supports_boost: bool,
    boost_active: bool,
    prepared: bool,
}

fn instance_view(state: &AppState, instance: Instance) -> InstanceView {
    let paths = &state.ctx.paths;
    let prepared = match instance.loader {
        instances::Loader::Fabric => {
            instance.loader_version.as_deref().map(|l| prepare::key(&instance.game_version, Some(l)))
        }
        instances::Loader::Vanilla => Some(prepare::key(&instance.game_version, None)),
    }
    .is_some_and(|key| prepare::quick(paths, &key).is_some());
    InstanceView {
        icon_data: (instance.icon == "custom").then(|| icon::instance_icon(paths, &instance.id)).flatten(),
        running: state.is_running(&instance.id),
        supports_bundled: bundled::ESSENTIALS.build(&instance.game_version).is_some() && instance.supports_bundled(),
        bundled_active: instance.bundled_active(),
        supports_boost: bundled::BOOST.build(&instance.game_version).is_some() && instance.supports_bundled(),
        boost_active: instance.boost_active(),
        prepared,
        instance,
    }
}

#[tauri::command]
pub async fn list_instances(state: State<'_, AppState>) -> Res<Vec<InstanceView>> {
    let paths = state.ctx.paths.clone();
    let list = blocking(move || Ok(instances::list(&paths))).await?;
    Ok(list.into_iter().map(|i| instance_view(&state, i)).collect())
}

#[tauri::command]
pub async fn create_instance(app: AppHandle, state: State<'_, AppState>, new: NewInstance) -> Res<InstanceView> {
    let paths = state.ctx.paths.clone();
    let instance = blocking(move || instances::create(&paths, new)).await?;
    {
        let mut settings = state.settings.write().unwrap();
        settings.selected_instance = Some(instance.id.clone());
        let _ = settings.save(&state.ctx.paths);
    }
    spawn_prepare(app, instance.id.clone(), false);
    Ok(instance_view(&state, instance))
}

#[tauri::command]
pub async fn update_instance(app: AppHandle, state: State<'_, AppState>, instance: Instance) -> Res<InstanceView> {
    let paths = state.ctx.paths.clone();
    let current = instances::load(&paths, &instance.id).map_err(info)?;
    let mut updated = Instance {
        // what only the launcher changes
        created: current.created,
        last_played: current.last_played,
        play_time_secs: current.play_time_secs,
        icon: current.icon.clone(),
        ..instance
    };
    let version_changed = updated.game_version != current.game_version || updated.loader != current.loader;
    if version_changed {
        if state.is_running(&updated.id) {
            return Err(coded("launch.running", "the game is running").info());
        }
        if updated.loader_version == current.loader_version {
            updated.loader_version = None;
        }
    }
    let saved = updated.clone();
    // While the game runs its mods are in use (and locked on Windows): the built-in mods follow the switches at
    // the next start.
    let running = state.is_running(&updated.id);
    blocking(move || {
        instances::save(&paths, &saved)?;
        if running {
            return Ok(());
        }
        bundled::sync(&paths, &saved)
    })
    .await?;
    if version_changed || (updated.cpvp_essentials && !current.cpvp_essentials) {
        spawn_prepare(app, updated.id.clone(), false);
    }
    let reloaded = instances::load(&state.ctx.paths, &updated.id).map_err(info)?;
    Ok(instance_view(&state, reloaded))
}

#[tauri::command]
pub async fn delete_instance(state: State<'_, AppState>, id: String) -> Res<()> {
    if state.is_running(&id) {
        return Err(coded("launch.running", "the game is running").info());
    }
    let paths = state.ctx.paths.clone();
    let target = id.clone();
    blocking(move || instances::delete(&paths, &target)).await?;
    let mut settings = state.settings.write().unwrap();
    if settings.selected_instance.as_deref() == Some(id.as_str()) {
        settings.selected_instance = instances::list(&state.ctx.paths).first().map(|i| i.id.clone());
        let _ = settings.save(&state.ctx.paths);
    }
    Ok(())
}

#[tauri::command]
pub async fn duplicate_instance(state: State<'_, AppState>, id: String) -> Res<InstanceView> {
    // The running game keeps its world files open (on Windows locked): the copy would fail halfway.
    if state.is_running(&id) {
        return Err(coded("launch.running", "close the game first").info());
    }
    let paths = state.ctx.paths.clone();
    let copy = blocking(move || instances::duplicate(&paths, &id)).await?;
    Ok(instance_view(&state, copy))
}

#[tauri::command]
pub async fn pick_instance_icon(app: AppHandle, state: State<'_, AppState>, id: String) -> Res<Option<InstanceView>> {
    let Some(path) = pick_one(&app, "Bilder", &["png", "jpg", "jpeg", "webp", "gif", "bmp"]).await else {
        return Ok(None);
    };
    let paths = state.ctx.paths.clone();
    let instance = blocking(move || icon::set_instance_icon(&paths, &id, &path)).await?;
    Ok(Some(instance_view(&state, instance)))
}

/// An image file dropped onto the instance picture.
#[tauri::command]
pub async fn set_instance_icon_bytes(state: State<'_, AppState>, id: String, path: String) -> Res<InstanceView> {
    let paths = state.ctx.paths.clone();
    let instance = blocking(move || icon::set_instance_icon(&paths, &id, &PathBuf::from(path))).await?;
    Ok(instance_view(&state, instance))
}

#[tauri::command]
pub async fn set_instance_preset(state: State<'_, AppState>, id: String, preset: String) -> Res<InstanceView> {
    let paths = state.ctx.paths.clone();
    let instance = blocking(move || icon::set_instance_preset(&paths, &id, &preset)).await?;
    Ok(instance_view(&state, instance))
}

/// Forgets the cached preparation and checks every file again.
#[tauri::command]
pub async fn repair_instance(app: AppHandle, state: State<'_, AppState>, id: String) -> Res<()> {
    let instance = instances::load(&state.ctx.paths, &id).map_err(info)?;
    if let Some(loader) = instance.loader_version.as_deref() {
        prepare::invalidate(&state.ctx.paths, &prepare::key(&instance.game_version, Some(loader)));
    }
    prepare::invalidate(&state.ctx.paths, &prepare::key(&instance.game_version, None));
    spawn_prepare(app, id, true);
    Ok(())
}

/// Prepares an instance in the background (downloads, checks), reporting progress under its id.
pub fn spawn_prepare(app: AppHandle, id: String, force: bool) {
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        let lock = state.prep_lock(&id);
        let _guard = lock.lock().await;
        let ctx = ctx(&state);
        let settings = state.settings();
        let Ok(mut instance) = instances::load(&ctx.paths, &id) else { return };
        let cancel = Cancel::new();
        state.tasks.lock().unwrap().insert(format!("prepare:{id}"), cancel.clone());
        let reporter = Reporter::new(id.clone(), Some(progress_sink(&app)));
        let result = async {
            let loader = play::ensure_loader(&ctx, &mut instance).await?;
            // The game first, the mods second: if Modrinth cannot be reached right now, Minecraft and Java are
            // still downloaded, and the mods are fetched again when the game starts.
            let key = prepare::key(&instance.game_version, loader.as_deref());
            if force || prepare::quick(&ctx.paths, &key).is_none() {
                let prepared =
                    prepare::prepare(&ctx, &instance.game_version, loader.as_deref(), &reporter, &cancel).await?;
                if settings.java_path.is_none() {
                    let java =
                        java::ensure(&ctx, &prepared.java_component, prepared.java_major, &reporter, &cancel).await?;
                    if settings.fast_start {
                        java::ensure_cds_base(&java).await;
                    }
                }
            }
            play::ensure_mods(&ctx, &instance, &reporter, &cancel).await?;
            Ok::<_, cpvp_core::Error>(())
        }
        .await;
        state.tasks.lock().unwrap().remove(&format!("prepare:{id}"));
        let payload = match &result {
            Ok(()) => serde_json::json!({ "id": id, "ok": true }),
            Err(e) => serde_json::json!({ "id": id, "ok": false, "error": e.info() }),
        };
        if let Err(e) = result {
            log::warn!("preparing {id} failed: {e}");
        }
        let _ = app.emit("prepared", payload);
    });
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Folder {
    Instance,
    Mods,
    Resourcepacks,
    Shaderpacks,
    Screenshots,
    Saves,
    CrashReports,
    Data,
    Logs,
}

#[tauri::command]
pub async fn open_folder(app: AppHandle, state: State<'_, AppState>, folder: Folder, id: Option<String>) -> Res<()> {
    let paths = &state.ctx.paths;
    let game = |id: &Option<String>| -> Res<PathBuf> {
        let id = id.as_deref().ok_or_else(|| coded("instance.invalid", "no instance").info())?;
        instances::check_id(id).map_err(info)?;
        Ok(paths.game_dir(id))
    };
    let path = match folder {
        Folder::Instance => game(&id)?,
        Folder::Mods => game(&id)?.join("mods"),
        Folder::Resourcepacks => game(&id)?.join("resourcepacks"),
        Folder::Shaderpacks => game(&id)?.join("shaderpacks"),
        Folder::Screenshots => game(&id)?.join("screenshots"),
        Folder::Saves => game(&id)?.join("saves"),
        Folder::CrashReports => game(&id)?.join("crash-reports"),
        Folder::Data => paths.root().to_path_buf(),
        Folder::Logs => paths.logs(),
    };
    std::fs::create_dir_all(&path).map_err(|e| info(e.into()))?;
    app.opener().open_path(path.display().to_string(), None::<&str>).map_err(|e| coded("io", e.to_string()).info())
}

// ---- content ----------------------------------------------------------------------------------

#[tauri::command]
pub async fn list_content(state: State<'_, AppState>, id: String, kind: Kind) -> Res<Vec<Item>> {
    let paths = state.ctx.paths.clone();
    blocking(move || {
        let instance = instances::load(&paths, &id)?;
        content::list(&paths, &instance, kind)
    })
    .await
}

async fn pick_one(app: &AppHandle, filter: &str, extensions: &[&str]) -> Option<PathBuf> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog().file().add_filter(filter, extensions).pick_file(move |file| {
        let _ = tx.send(file.and_then(|f| f.into_path().ok()));
    });
    rx.await.ok().flatten()
}

#[tauri::command]
pub async fn pick_content(app: AppHandle, state: State<'_, AppState>, id: String) -> Res<Vec<ImportResult>> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .add_filter("Mods, Ressourcenpakete, Shader", &["jar", "zip"])
        .add_filter("Alle Dateien", &["*"])
        .pick_files(move |files| {
            let paths: Vec<PathBuf> =
                files.unwrap_or_default().into_iter().filter_map(|f| f.into_path().ok()).collect();
            let _ = tx.send(paths);
        });
    let files = rx.await.unwrap_or_default();
    if files.is_empty() {
        return Ok(Vec::new());
    }
    import(&state, id, files).await
}

async fn import(state: &AppState, id: String, files: Vec<PathBuf>) -> Res<Vec<ImportResult>> {
    let paths = state.ctx.paths.clone();
    blocking(move || {
        let instance = instances::load(&paths, &id)?;
        Ok(content::import(&paths, &instance, &files))
    })
    .await
}

/// Files dropped onto the window.
#[tauri::command]
pub async fn import_content(state: State<'_, AppState>, id: String, paths: Vec<String>) -> Res<Vec<ImportResult>> {
    import(&state, id, paths.into_iter().take(200).map(PathBuf::from).collect()).await
}

#[tauri::command]
pub async fn toggle_content(
    state: State<'_, AppState>,
    id: String,
    kind: Kind,
    file: String,
    enabled: bool,
) -> Res<String> {
    let paths = state.ctx.paths.clone();
    blocking(move || {
        let instance = instances::load(&paths, &id)?;
        content::set_enabled(&paths, &instance, kind, &file, enabled)
    })
    .await
}

#[tauri::command]
pub async fn remove_content(state: State<'_, AppState>, id: String, kind: Kind, file: String) -> Res<()> {
    let paths = state.ctx.paths.clone();
    blocking(move || {
        let instance = instances::load(&paths, &id)?;
        content::remove(&paths, &instance, kind, &file)
    })
    .await
}

// ---- Modrinth ---------------------------------------------------------------------------------

#[tauri::command]
pub async fn mr_search(state: State<'_, AppState>, query: SearchQuery) -> Res<SearchResponse> {
    modrinth::search(&state.ctx, &query).await.map_err(info)
}

#[tauri::command]
pub async fn mr_project(state: State<'_, AppState>, id: String) -> Res<Project> {
    modrinth::project(&state.ctx, &id).await.map_err(info)
}

#[tauri::command]
pub async fn mr_versions(
    state: State<'_, AppState>,
    id: String,
    instance_id: Option<String>,
    kind: Option<Kind>,
) -> Res<Vec<Version>> {
    match instance_id {
        Some(instance_id) => {
            let instance = instances::load(&state.ctx.paths, &instance_id).map_err(info)?;
            let loaders = kind.map(|k| modrinth::loaders_for(k, &instance)).unwrap_or_default();
            modrinth::versions(&state.ctx, &id, &loaders, std::slice::from_ref(&instance.game_version))
                .await
                .map_err(info)
        }
        None => modrinth::versions(&state.ctx, &id, &[], &[]).await.map_err(info),
    }
}

#[tauri::command]
pub async fn mr_install(
    app: AppHandle,
    state: State<'_, AppState>,
    instance_id: String,
    project_id: String,
    version_id: Option<String>,
) -> Res<Vec<Installed>> {
    let instance = instances::load(&state.ctx.paths, &instance_id).map_err(info)?;
    let cancel = Cancel::new();
    let task = format!("install:{project_id}");
    state.tasks.lock().unwrap().insert(task.clone(), cancel.clone());
    let reporter = Reporter::new(task.clone(), Some(progress_sink(&app)));
    let result =
        modrinth::install(&ctx(&state), &instance, &project_id, version_id.as_deref(), &reporter, &cancel).await;
    state.tasks.lock().unwrap().remove(&task);
    result.map_err(info)
}

#[tauri::command]
pub async fn mr_installed(state: State<'_, AppState>, instance_id: String) -> Res<Vec<String>> {
    let instance = instances::load(&state.ctx.paths, &instance_id).map_err(info)?;
    Ok(modrinth::installed_projects(&state.ctx, &instance))
}

/// Sets the graphics options for high frame rates in the instance's options.txt.
#[tauri::command]
pub async fn apply_fps_options(state: State<'_, AppState>, id: String) -> Res<usize> {
    if state.is_running(&id) {
        return Err(coded("launch.running", "close the game first: it saves its options when it closes").info());
    }
    let paths = state.ctx.paths.clone();
    blocking(move || cpvp_core::fps::apply_options(&paths, &id)).await
}

/// The built-in CPVP Essentials' settings of an instance (empty: the mod's defaults apply).
#[tauri::command]
pub async fn essentials_settings(
    state: State<'_, AppState>,
    id: String,
) -> Res<serde_json::Map<String, serde_json::Value>> {
    cpvp_core::essentials::read(&state.ctx.paths, &id).map_err(info)
}

/// Changes CPVP Essentials settings; the mod applies them within a second, also while the game runs.
#[tauri::command]
pub async fn save_essentials_settings(
    state: State<'_, AppState>,
    id: String,
    changes: serde_json::Map<String, serde_json::Value>,
) -> Res<serde_json::Map<String, serde_json::Value>> {
    cpvp_core::essentials::write(&state.ctx.paths, &id, &changes).map_err(info)
}

/// The built-in CPVP Boost's switches of an instance (never saved: all on).
#[tauri::command]
pub async fn boost_settings(state: State<'_, AppState>, id: String) -> Res<serde_json::Map<String, serde_json::Value>> {
    cpvp_core::fps::boost_settings(&state.ctx.paths, &id).map_err(info)
}

/// Changes CPVP Boost's switches; the mod applies them within a second, also while the game runs.
#[tauri::command]
pub async fn save_boost_settings(
    state: State<'_, AppState>,
    id: String,
    changes: serde_json::Map<String, serde_json::Value>,
) -> Res<serde_json::Map<String, serde_json::Value>> {
    cpvp_core::fps::save_boost_settings(&state.ctx.paths, &id, &changes).map_err(info)
}

/// Gives files of an instance that came from elsewhere their Modrinth project and logo.
#[tauri::command]
pub async fn mr_identify(state: State<'_, AppState>, instance_id: String, kind: Kind) -> Res<usize> {
    let instance = instances::load(&state.ctx.paths, &instance_id).map_err(info)?;
    modrinth::identify(&state.ctx, &instance, kind).await.map_err(info)
}

#[tauri::command]
pub async fn mr_image(state: State<'_, AppState>, url: String) -> Res<String> {
    if !state.settings().modrinth_images {
        return Err(coded("modrinth.images_off", "pictures are switched off").info());
    }
    modrinth::image(&state.ctx, &url).await.map_err(info)
}

// ---- playing ----------------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchView {
    startup_ms: u64,
    fast_path: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct GameState {
    id: String,
    running: bool,
    exit: Option<ExitInfo>,
}

#[derive(Clone, Serialize)]
struct LogBatch {
    id: String,
    lines: Vec<OutputLine>,
}

#[tauri::command]
pub async fn launch(app: AppHandle, state: State<'_, AppState>, id: String) -> Res<LaunchView> {
    if state.is_running(&id) {
        return Err(coded("launch.running", "the game is already running").info());
    }
    let settings = state.settings();
    let uuid = selected_account(&state).ok_or_else(|| coded("auth.no_account", "no account signed in").info())?;
    let auth =
        state.accounts.launch_auth(&state.ctx.http, settings.client_id().as_deref(), &uuid).await.map_err(info)?;

    let lock = state.prep_lock(&id);
    let _guard = lock.lock().await;
    // A second start that waited for the lock must not start the game a second time.
    if state.is_running(&id) {
        return Err(coded("launch.running", "the game is already running").info());
    }
    let mut instance = instances::load(&state.ctx.paths, &id).map_err(info)?;
    {
        let mut s = state.settings.write().unwrap();
        s.selected_instance = Some(id.clone());
        let _ = s.save(&state.ctx.paths);
    }
    let cancel = Cancel::new();
    state.tasks.lock().unwrap().insert(format!("launch:{id}"), cancel.clone());
    let reporter = Reporter::new(id.clone(), Some(progress_sink(&app)));

    state.logs.lock().unwrap().insert(id.clone(), VecDeque::new());
    let pending: Arc<Mutex<Vec<OutputLine>>> = Arc::default();
    let on_output = {
        let app = app.clone();
        let pending = pending.clone();
        let id = id.clone();
        Arc::new(move |line: OutputLine| {
            let state = app.state::<AppState>();
            if let Some(log) = state.logs.lock().unwrap().get_mut(&id) {
                if log.len() >= LOG_LINES {
                    log.pop_front();
                }
                log.push_back(line.clone());
            }
            pending.lock().unwrap().push(line);
        })
    };
    let result = play::play(&ctx(&state), &settings, &mut instance, auth, &reporter, &cancel, on_output).await;
    state.tasks.lock().unwrap().remove(&format!("launch:{id}"));
    let started = result.map_err(info)?;
    let game = Arc::new(started.game);
    state.running.lock().unwrap().insert(id.clone(), Running { game: game.clone() });
    let _ = app.emit("game-state", GameState { id: id.clone(), running: true, exit: None });

    if let Some(window) = app.get_webview_window("main") {
        match settings.after_launch {
            AfterLaunch::Keep => {}
            AfterLaunch::Minimize => {
                let _ = window.minimize();
            }
            AfterLaunch::Close => {
                let _ = window.hide();
            }
        }
    }

    // Output to the console view, a few times per second.
    {
        let app = app.clone();
        let id = id.clone();
        let game = game.clone();
        tauri::async_runtime::spawn(async move {
            loop {
                let done = game.exited().is_some();
                let lines = std::mem::take(&mut *pending.lock().unwrap());
                if !lines.is_empty() {
                    let _ = app.emit("game-log", LogBatch { id: id.clone(), lines });
                }
                if done {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(150)).await;
            }
        });
    }
    // The end of the session: play time, window, exit code.
    {
        let app = app.clone();
        let id = id.clone();
        let started_at = now_secs();
        tauri::async_runtime::spawn(async move {
            let exit = game.wait().await;
            let state = app.state::<AppState>();
            let _ = instances::record_session(&state.ctx.paths, &id, started_at, exit.seconds);
            state.running.lock().unwrap().remove(&id);
            let crashed = !exit.killed && exit.code.is_some_and(|c| c != 0);
            let after = state.settings().after_launch;
            if after == AfterLaunch::Close && !crashed && state.running.lock().unwrap().is_empty() {
                app.exit(0);
                return;
            }
            if let Some(window) = app.get_webview_window("main") {
                if crashed || after != AfterLaunch::Keep {
                    let _ = window.show();
                    let _ = window.unminimize();
                    let _ = window.set_focus();
                }
            }
            let _ = app.emit("game-state", GameState { id, running: false, exit: Some(exit) });
        });
    }
    Ok(LaunchView { startup_ms: started.startup_ms as u64, fast_path: started.fast_path })
}

#[tauri::command]
pub async fn cancel_task(state: State<'_, AppState>, task: String) -> Res<()> {
    if let Some(cancel) = state.tasks.lock().unwrap().get(&task) {
        cancel.cancel();
    }
    Ok(())
}

#[tauri::command]
pub async fn kill_game(state: State<'_, AppState>, id: String) -> Res<()> {
    if let Some(running) = state.running.lock().unwrap().get(&id) {
        running.game.kill();
    }
    Ok(())
}

#[tauri::command]
pub async fn game_log(state: State<'_, AppState>, id: String) -> Res<Vec<OutputLine>> {
    Ok(state.logs.lock().unwrap().get(&id).map(|l| l.iter().cloned().collect()).unwrap_or_default())
}

// ---- privacy ----------------------------------------------------------------------------------

#[tauri::command]
pub async fn privacy_overview(app: AppHandle) -> Res<Overview> {
    blocking(move || {
        let state = app.state::<AppState>();
        Ok(privacy::overview(&state.ctx.paths, &state.accounts))
    })
    .await
}

#[tauri::command]
pub async fn export_data(app: AppHandle) -> Res<Option<String>> {
    let name = format!("cpvp-launcher-daten-{}.zip", cpvp_core::logger::date_string(now_secs()));
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog().file().set_file_name(&name).add_filter("ZIP", &["zip"]).save_file(move |file| {
        let _ = tx.send(file.and_then(|f| f.into_path().ok()));
    });
    let Some(dest) = rx.await.ok().flatten() else { return Ok(None) };
    let shown = dest.display().to_string();
    blocking(move || {
        let state = app.state::<AppState>();
        privacy::export(&state.ctx.paths, &state.accounts, &dest)
    })
    .await?;
    Ok(Some(shown))
}

#[tauri::command]
pub async fn erase_data(app: AppHandle, state: State<'_, AppState>, scope: EraseScope) -> Res<()> {
    if !state.running.lock().unwrap().is_empty() {
        return Err(coded("launch.running", "close the game first").info());
    }
    for (_, cancel) in state.tasks.lock().unwrap().drain() {
        cancel.cancel();
    }
    let handle = app.clone();
    blocking(move || {
        let state = handle.state::<AppState>();
        privacy::erase(&state.ctx.paths, &state.accounts, scope)
    })
    .await?;
    log::info!("data erased ({scope:?}), restarting");
    app.restart();
}

#[tauri::command]
pub async fn cleanup_logs(state: State<'_, AppState>) -> Res<usize> {
    let paths = state.ctx.paths.clone();
    blocking(move || {
        let mut removed = 0;
        if let Ok(entries) = std::fs::read_dir(paths.logs()) {
            for entry in entries.flatten() {
                if std::fs::remove_file(entry.path()).is_ok() {
                    removed += 1;
                }
            }
        }
        Ok(removed)
    })
    .await
}

/// Opens a web page in the user's browser (only `https://`).
#[tauri::command]
pub async fn open_url(app: AppHandle, url: String) -> Res<()> {
    let parsed = url::Url::parse(&url).map_err(|_| coded("url.invalid", "invalid link").info())?;
    if parsed.scheme() != "https" || parsed.host_str().is_none() {
        return Err(coded("url.invalid", "only https links are opened").info());
    }
    app.opener().open_url(parsed.as_str(), None::<&str>).map_err(|e| coded("url.failed", e.to_string()).info())
}

/// Background work after the window is up: get the selected instance ready (first start), or check it
/// once a day, so that "Play" can start right away.
pub fn after_start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(2)).await;
        let state = app.state::<AppState>();
        let settings = state.settings();
        let Some(id) = settings
            .selected_instance
            .clone()
            .or_else(|| instances::list(&state.ctx.paths).first().map(|i| i.id.clone()))
        else {
            return;
        };
        let Ok(instance) = instances::load(&state.ctx.paths, &id) else { return };
        let key = match (&instance.loader, &instance.loader_version) {
            (instances::Loader::Fabric, Some(loader)) => Some(prepare::key(&instance.game_version, Some(loader))),
            (instances::Loader::Vanilla, _) => Some(prepare::key(&instance.game_version, None)),
            _ => None,
        };
        if key.as_ref().is_none_or(|k| prepare::quick(&state.ctx.paths, k).is_none()) {
            spawn_prepare(app.clone(), id, false);
        } else if !state.is_running(&id) {
            let lock = state.prep_lock(&id);
            let _guard = lock.lock().await;
            if let Err(e) = play::background_check(&ctx(&state), &settings, &instance).await {
                log::warn!("background check of {id}: {e}");
            }
        }
    });
}
