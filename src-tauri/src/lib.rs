mod crash_analyzer;
mod downloads;
mod games;
mod jdk;
mod launcher;
mod loaders;
mod logging;
mod logs;
mod mods;
mod network;
mod optimize;
mod mp_profile;
mod mp_relay;
mod mp_signaling;
mod multiplayer;
mod packs;
mod recommend;
mod settings;
mod skins;
mod utils;
mod vlink;

use tauri::Manager;

#[tauri::command]
fn exit_app() {
    std::process::exit(0);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // 初始化企业级日志系统
            let app_dir = app.path().app_data_dir()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            let logs_dir = format!("{}/logs", app_dir);
            crate::logging::init(&logs_dir);

            let screen = crate::optimize::get_primary_screen(&app.handle());
            let scale = screen.scale_factor.max(1.0);
            let logical_w = (screen.width as f64 / scale) as u32;
            let logical_h = (screen.height as f64 / scale) as u32;
            let win_w = ((logical_w as f64 * 0.72) as u32).min(1480);
            let win_h = ((logical_h as f64 * 0.78) as u32).min(920);
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_size(tauri::PhysicalSize::new(win_w, win_h));
                let _ = window.center();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            games::fetch_version_manifest,
            games::download_version,
            games::cancel_download,
            games::repair_version,
            games::delete_version,
            games::get_installed_versions,
            mods::search_mods,
            mods::install_mod,
            mods::get_mod_files,
            mods::get_project_versions,
            mods::get_project_dependencies,
            mods::install_file,
            network::check_network,
            mods::get_installed_mods,
            mods::toggle_mod,
            mods::delete_mod,
            mods::install_to_directory,
            mods::get_installed_files,
            mods::open_folder,
            downloads::get_downloaded_items,
            downloads::delete_downloaded_item,
            skins::list_skins,
            skins::upload_skin,
            skins::apply_skin,
            skins::rename_skin,
            skins::delete_skin,
            skins::reset_skin,
            packs::install_pack_from_zip,
            packs::install_pack_from_curseforge,
            logging::get_log_dates,
            logging::query_logs,
            logging::get_log_detail,
            logs::clear_logs,
            logs::log_event,
            logs::get_game_log,
            settings::check_java,
            settings::get_default_install_dir,
            settings::detect_system,
            settings::get_config,
            settings::save_config,
            launcher::launch_minecraft,
            launcher::stop_minecraft,
            jdk::fetch_jdk_versions,
            jdk::install_downloaded_jdk,
            jdk::detect_system_jdks,
            jdk::ensure_jdk_for_version,
            jdk::scan_downloaded_jdk_installers,
            loaders::fetch_fabric_loaders,
            loaders::install_fabric_loader,
            loaders::fetch_forge_versions,
            loaders::install_forge,
            loaders::fetch_quilt_loaders,
            loaders::install_quilt_loader,
            crash_analyzer::analyze_crash_log,
            vlink::get_or_create_nickname,
            vlink::save_vlink_session,
            vlink::load_vlink_session,
            vlink::clear_vlink_session,
            recommend::get_recommendations,
            multiplayer::mp_ping,
            multiplayer::create_room,
            multiplayer::join_room,
            multiplayer::leave_room,
            multiplayer::destroy_room,
            multiplayer::get_room_status,
            multiplayer::get_member_list,
            multiplayer::start_game_tunnel,
            multiplayer::stop_game_tunnel,
            mp_profile::create_mp_profile,
            mp_profile::sync_mods,
            mp_profile::get_mp_profile_status,
            exit_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
