use harbor_domain::Session;
use tauri::State;

use crate::state::AppState;

#[tauri::command]
pub fn list_sessions(state: State<'_, AppState>) -> Result<Vec<Session>, String> {
    state.sessions.recent().map_err(|e| e.to_string())
}
