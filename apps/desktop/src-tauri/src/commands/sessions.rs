use std::path::Path;

use harbor_app::ports::Git;
use harbor_domain::{
    Activity, FileDiff, GitStatus, MemoryFile, SearchHit, Session, SessionId, Turn, UsageReport,
};
use tauri::State;

use crate::state::AppState;

// Reading every session file takes long enough to freeze the window, so these run off the main thread.
#[tauri::command(async)]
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

#[tauri::command(async)]
pub fn search_sessions(
    state: State<'_, AppState>,
    query: String,
    regex: bool,
) -> Result<Vec<SearchHit>, String> {
    state
        .sessions
        .search(&query, regex)
        .map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn get_usage_report(state: State<'_, AppState>) -> Result<UsageReport, String> {
    state.sessions.usage().map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn get_activity(
    state: State<'_, AppState>,
    project: String,
    id: String,
) -> Result<Activity, String> {
    state
        .sessions
        .activity(&project, &SessionId(id))
        .map_err(|e| e.to_string())
}

#[derive(serde::Serialize)]
pub struct ImagePreview {
    mime: &'static str,
    /// Base64, ready for a `data:` URL.
    before: Option<String>,
    after: Option<String>,
}

fn image_mime(file: &str) -> Option<&'static str> {
    let extension = Path::new(file).extension()?.to_str()?.to_ascii_lowercase();
    Some(match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "svg" => "image/svg+xml",
        _ => return None,
    })
}

#[tauri::command(async)]
pub fn get_image_preview(
    state: State<'_, AppState>,
    project: String,
    id: String,
    file: String,
) -> Result<ImagePreview, String> {
    use base64::{engine::general_purpose::STANDARD, Engine};

    let mime = image_mime(&file).ok_or("not an image file")?;
    let session = state
        .sessions
        .find(&project, &SessionId(id))
        .map_err(|e| e.to_string())?;
    let folder = session.details.cwd.ok_or("this session has no folder")?;
    let versions = state
        .git
        .versions(Path::new(&folder), &file)
        .map_err(|e| e.to_string())?;
    let encode = |bytes: Option<Vec<u8>>| bytes.map(|b| STANDARD.encode(b));
    Ok(ImagePreview {
        mime,
        before: encode(versions.before),
        after: encode(versions.after),
    })
}

#[tauri::command(async)]
pub fn get_memory(
    state: State<'_, AppState>,
    project: Option<String>,
    id: Option<String>,
) -> Result<Vec<MemoryFile>, String> {
    let id = id.map(SessionId);
    let session = project.as_deref().zip(id.as_ref());
    state.sessions.memory(session).map_err(|e| e.to_string())
}
