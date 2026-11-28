use std::path::Path;

use harbor_app::ports::Git;
use harbor_domain::{FileDiff, GitStatus, Session, SessionId, Turn};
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

#[tauri::command]
pub fn get_git_status(
    state: State<'_, AppState>,
    project: String,
    id: String,
) -> Result<Option<GitStatus>, String> {
    let session = state
        .sessions
        .find(&project, &SessionId(id))
        .map_err(|e| e.to_string())?;
    let Some(folder) = session.details.cwd else {
        return Ok(None);
    };
    state
        .git
        .status(Path::new(&folder))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_pinned(state: State<'_, AppState>, id: String, pinned: bool) -> Result<(), String> {
    state
        .sessions
        .set_pinned(&SessionId(id), pinned)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_file_diff(
    state: State<'_, AppState>,
    project: String,
    id: String,
    file: String,
) -> Result<FileDiff, String> {
    let session = state
        .sessions
        .find(&project, &SessionId(id))
        .map_err(|e| e.to_string())?;
    let folder = session.details.cwd.ok_or("this session has no folder")?;
    state
        .git
        .diff(Path::new(&folder), &file)
        .map_err(|e| e.to_string())
}
