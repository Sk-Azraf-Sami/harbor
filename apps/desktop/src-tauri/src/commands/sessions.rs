use harbor_domain::{Session, SessionId, Turn};
use tauri::State;

use crate::state::AppState;

#[tauri::command]
pub fn list_sessions(state: State<'_, AppState>) -> Result<Vec<Session>, String> {
    state.sessions.recent().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_transcript(
    state: State<'_, AppState>,
    project: String,
    id: String,
) -> Result<Vec<Turn>, String> {
    state
        .sessions
        .transcript(&project, &SessionId(id))
        .map_err(|e| e.to_string())
}
