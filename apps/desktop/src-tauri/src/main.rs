#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod events;
mod links;
mod state;

fn main() {
    tauri::Builder::default()
        // First, so a second launch hands its link to the running window and exits before doing anything else.
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .plugin(tauri_plugin_deep_link::init())
        .setup(|app| {
            links::listen(app.handle());
            Ok(())
        })
        .manage(state::AppState::new())
        .invoke_handler(tauri::generate_handler![
            links::initial_session,
            commands::app::get_data_paths,
            commands::app::open_in_editor,
            commands::app::open_external_terminal,
            commands::app::get_live_status,
            commands::app::notify,
            commands::app::run_automation,
            commands::app::list_scripts,
            commands::app::run_script,
            commands::folders::list_folders,
            commands::folders::create_folder,
            commands::folders::rename_folder,
            commands::folders::delete_folder,
            commands::folders::move_session,
            commands::schedules::list_schedules,
            commands::schedules::save_schedule,
            commands::schedules::delete_schedule,
            commands::schedules::take_due_schedules,
            commands::sessions::list_sessions,
            commands::sessions::get_transcript,
            commands::sessions::get_activity,
            commands::sessions::search_sessions,
            commands::sessions::get_usage_report,
            commands::sessions::get_memory,
            commands::sessions::get_config,
            commands::sessions::get_git_status,
            commands::sessions::get_file_diff,
            commands::sessions::get_image_preview,
            commands::sessions::set_pinned,
            commands::sessions::set_archived,
            commands::sessions::rename_session,
            commands::sessions::export_session,
            commands::terminal::resume_session,
            commands::terminal::open_shell,
            commands::terminal::start_session,
            commands::terminal::terminal_write,
            commands::terminal::terminal_resize,
            commands::terminal::terminal_close
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Harbor");
}
