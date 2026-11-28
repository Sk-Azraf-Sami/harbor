use tauri::State;

use crate::state::{AppState, DataPaths};

#[tauri::command]
pub fn get_data_paths(state: State<'_, AppState>) -> DataPaths {
    state.paths.clone()
}
