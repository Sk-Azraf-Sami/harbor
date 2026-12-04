#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod events;
mod links;
mod state;

fn main() {
    // `hook <event>` records a Claude Code hook event without opening a window, so the plugin still
    // works where the separate `harbor` command was not installed.
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("hook") => return hook(&args.next().unwrap_or_default()),
        Some("statusline") => {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            std::process::exit(harbor_hooks::run_statusline(&args.collect::<Vec<_>>(), now))
        }
        // Answered here, before anything can hand this launch over to a window that is already open.
        Some("--version" | "-V") => return println!("harbor-desktop {}", env!("CARGO_PKG_VERSION")),
        Some("--help" | "-h") => {
            return println!(
                "Harbor {}\n\nUsage: harbor-desktop [harbor://session/<id>]\n\nOpens the window, or brings the open one forward. For listing, searching and exporting\nfrom a terminal, use the `harbor` command.",
                env!("CARGO_PKG_VERSION")
            )
        }
        _ => {}
    }

    tauri::Builder::default()
        // First, so a second launch hands its link to the running window and exits before doing anything else.
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            remember_own_path();
            links::listen(app.handle());
            Ok(())
        })
        .manage(state::AppState::new())
        .invoke_handler(tauri::generate_handler![
            links::initial_session,
            commands::app::get_data_paths,
            commands::app::open_in_editor,
            commands::app::pick_folder,
            commands::app::check_folder,
            commands::app::open_url,
            commands::app::open_external_terminal,
            commands::app::load_ui_state,
            commands::app::save_ui_state,
            commands::app::get_live_status,
            commands::plan::get_plan_status,
            commands::plan::get_plan_setup,
            commands::plan::set_plan_setup,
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
            commands::sessions::get_attachments,
            commands::sessions::get_pasted_image,
            commands::sessions::get_config,
            commands::sessions::get_git_status,
            commands::sessions::get_file_diff,
            commands::sessions::get_image_preview,
            commands::sessions::set_pinned,
            commands::sessions::delete_session,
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

/// Never fails and never prints: a hook that did either would get in Claude Code's way.
fn hook(event: &str) {
    use std::io::Read;

    const MAX_INPUT_BYTES: u64 = 1 << 20;
    let mut input = String::new();
    let _ = std::io::stdin()
        .take(MAX_INPUT_BYTES)
        .read_to_string(&mut input);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let _ = harbor_hooks::record(&harbor_hooks::default_dir(), event, &input, now);
}

/// Leaves a note saying where this program is, so the live status plugin can find it when it is not
/// on `PATH`. An AppImage is the usual case: `APPIMAGE` names the file the user actually runs.
fn remember_own_path() {
    let own = std::env::var_os("APPIMAGE")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::current_exe().ok());
    let Some(own) = own else { return };
    let note = harbor_hooks::default_dir().with_file_name("app-path");
    if let Some(folder) = note.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let _ = std::fs::write(note, own.to_string_lossy().as_bytes());
}
