#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod events;
mod state;

fn main() {
    tauri::Builder::default()
        .manage(state::AppState::new())
        .invoke_handler(tauri::generate_handler![commands::sessions::list_sessions])
        .run(tauri::generate_context!())
        .expect("failed to start Harbor");
}
