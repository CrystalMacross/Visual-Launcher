//! The CPVP Launcher window: a thin layer between the UI (`../ui`) and `cpvp-core`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod state;

use tauri::Manager;

fn main() {
    tauri::Builder::default()
        // A second start only brings the running launcher to the front (two launchers would fight over files).
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let state = state::AppState::init()?;
            app.manage(state);
            commands::after_start(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::get_settings,
            commands::save_settings,
            commands::list_accounts,
            commands::login,
            commands::cancel_login,
            commands::logout,
            commands::select_account,
            commands::account_avatar,
            commands::game_versions,
            commands::loader_versions,
            commands::list_instances,
            commands::create_instance,
            commands::update_instance,
            commands::delete_instance,
            commands::duplicate_instance,
            commands::pick_instance_icon,
            commands::set_instance_icon_bytes,
            commands::set_instance_preset,
            commands::repair_instance,
            commands::open_folder,
            commands::list_content,
            commands::pick_content,
            commands::import_content,
            commands::toggle_content,
            commands::remove_content,
            commands::mr_search,
            commands::mr_project,
            commands::mr_versions,
            commands::mr_install,
            commands::mr_installed,
            commands::mr_image,
            commands::mr_identify,
            commands::essentials_settings,
            commands::apply_fps_options,
            commands::save_essentials_settings,
            commands::boost_settings,
            commands::save_boost_settings,
            commands::launch,
            commands::cancel_task,
            commands::kill_game,
            commands::game_log,
            commands::privacy_overview,
            commands::export_data,
            commands::erase_data,
            commands::cleanup_logs,
            commands::open_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running the CPVP Launcher");
}
