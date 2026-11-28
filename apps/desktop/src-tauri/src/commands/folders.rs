use harbor_domain::{Folder, SessionId};
use tauri::State;

use crate::state::AppState;

#[tauri::command]
pub fn list_folders(state: State<'_, AppState>) -> Result<Vec<Folder>, String> {
    state.sessions.folders().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_folder(state: State<'_, AppState>, name: String) -> Result<Folder, String> {
    state
        .sessions
        .create_folder(&name)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn rename_folder(state: State<'_, AppState>, id: u32, name: String) -> Result<(), String> {
    state
        .sessions
        .rename_folder(id, &name)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_folder(state: State<'_, AppState>, id: u32) -> Result<(), String> {
    state.sessions.delete_folder(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn move_session(
    state: State<'_, AppState>,
    id: String,
    folder: Option<u32>,
) -> Result<(), String> {
    state
        .sessions
        .move_to_folder(&SessionId(id), folder)
        .map_err(|e| e.to_string())
}
