pub mod ai_copilot;
pub mod cleaner;
pub mod clients;
pub mod commands;
pub mod db;
pub mod devops;
pub mod disk_analyzer;
pub mod git_providers;
pub mod gitcmd;
pub mod gitignore;
pub mod knowledge;
pub mod opener;
pub mod pathenv;
pub mod processes;
pub mod secrets;
pub mod settings_policy;
pub mod social_bridge;
pub mod studio;
pub mod telemetry;
pub mod uptime;
pub mod workspace;

use commands::AppState;
use db::{default_db_path, Database};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let db = Database::open(default_db_path()).expect("failed to initialize AffeXDesk database");

    let secrets = secrets::KeychainStore;
    // Eski sürümler token'ları SQLite'a yazıyordu; anahtarlığa taşı. Başarısız olursa değer
    // veritabanında kalır ve bir sonraki açılışta yeniden denenir.
    let _ = secrets::migrate_legacy_tokens(&db, &secrets);

    let auto_open_hud = db
        .get_setting("floating_hud_enabled")
        .ok()
        .flatten()
        .map(|v| v == "true")
        .unwrap_or(false);

    tauri::Builder::default()
        .manage(AppState {
            db,
            secrets: Box::new(secrets),
        })
        .on_window_event(|window, event| {
            use tauri::{Emitter, Manager};
            // Closing the HUD by any route (its X, the OS) must update the saved flag and the UI.
            if window.label() == commands::FLOATING_HUD_LABEL
                && matches!(event, tauri::WindowEvent::Destroyed)
            {
                let app = window.app_handle();
                let _ = app
                    .state::<AppState>()
                    .db
                    .set_setting("floating_hud_enabled", "false");
                let _ = app.emit(commands::FLOATING_HUD_EVENT, false);
            }
        })
        .setup(move |app| {
            if auto_open_hud {
                let _ = commands::open_or_close_floating_hud(app.handle(), true);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_version,
            commands::get_system_metrics,
            commands::scan_dev_processes,
            commands::kill_dev_process,
            commands::list_workspaces,
            commands::add_workspace,
            commands::remove_workspace,
            commands::pick_workspace_dir,
            commands::scan_workspaces,
            commands::clean_project_caches,
            commands::save_project_url,
            commands::check_uptime,
            commands::open_in_file_manager,
            commands::open_in_ide,
            commands::open_url,
            commands::get_settings,
            commands::save_settings,
            commands::check_git_providers,
            commands::list_remote_repos,
            commands::clone_repo,
            commands::create_local_project,
            commands::fetch_social_snapshot,
            commands::inspect_knowledge_hub,
            commands::search_knowledge_hub,
            commands::check_ai_status,
            commands::ai_chat,
            commands::scan_creative_caches,
            commands::inspect_media_file,
            commands::pick_media_file,
            commands::scan_local_ai_models,
            commands::inspect_docker,
            commands::docker_container_action,
            commands::scan_env_hygiene,
            commands::preview_focus_mode_render,
            commands::activate_focus_mode,
            commands::check_full_disk_access,
            commands::open_full_disk_access_settings,
            commands::get_cached_disk_breakdown,
            commands::scan_disk_breakdown,
            commands::move_path_to_trash,
            commands::prepare_permanent_delete,
            commands::delete_path_permanently,
            commands::scan_disk_ai_models,
            commands::get_cached_cleaner_scan,
            commands::scan_system_cleaner,
            commands::run_system_cleaner,
            commands::restart_docker_desktop,
            commands::list_clients,
            commands::save_client,
            commands::delete_client,
            commands::connect_remote_client,
            commands::list_client_projects,
            commands::save_client_project,
            commands::delete_client_project,
            commands::set_floating_hud,
            commands::get_floating_hud_status,
            commands::focus_main_window,
            commands::audit_project_rules,
            commands::apply_project_rule_fix,
            commands::get_devops_rules_config,
            commands::save_devops_rules_config,
            commands::get_audio_playback_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AffeXDesk");
}
