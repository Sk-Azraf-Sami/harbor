use std::{
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
};

use harbor_app::{ports::Git, ExportFormat};
use harbor_domain::{
    Activity, Attachment, ClaudeConfig, FileDiff, GitStatus, MemoryFile, PastedImage, SearchHit,
    Session, SessionId, Turn, UsageReport,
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
pub fn set_archived(state: State<'_, AppState>, id: String, archived: bool) -> Result<(), String> {
    state
        .sessions
        .set_archived(&SessionId(id), archived)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn rename_session(state: State<'_, AppState>, id: String, title: String) -> Result<(), String> {
    state
        .sessions
        .rename(&SessionId(id), &title)
        .map_err(|e| e.to_string())
}

/// Writes the transcript into the Downloads folder and returns the new file's path.
#[tauri::command(async)]
pub fn export_session(
    state: State<'_, AppState>,
    project: String,
    id: String,
    format: ExportFormat,
) -> Result<PathBuf, String> {
    let id = SessionId(id);
    let session = state
        .sessions
        .find(&project, &id)
        .map_err(|e| e.to_string())?;
    let text = state
        .sessions
        .export(format, &project, &id)
        .map_err(|e| e.to_string())?;
    let folder = PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("Downloads");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let stem = harbor_app::file_stem(&session);
    for attempt in 1..100 {
        let name = match attempt {
            1 => format!("{stem}.{}", format.extension()),
            n => format!("{stem}-{n}.{}", format.extension()),
        };
        let path = folder.join(name);
        // `create_new` refuses an existing file, so an earlier export is never overwritten.
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("too many exports of this session in Downloads".into())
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

#[tauri::command(async)]
pub fn get_config(
    state: State<'_, AppState>,
    project: Option<String>,
    id: Option<String>,
) -> Result<ClaudeConfig, String> {
    let id = id.map(SessionId);
    let session = project.as_deref().zip(id.as_ref());
    state.sessions.config(session).map_err(|e| e.to_string())
}

/// Moves a session's files to the desktop's trash, from where they can be put back. Nothing is erased.
#[tauri::command(async)]
pub fn delete_session(
    state: State<'_, AppState>,
    project: String,
    id: String,
) -> Result<(), String> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let files = state
        .sessions
        .files_to_delete(&project, &SessionId(id), now)
        .map_err(|e| e.to_string())?;
    let done = harbor_host::HostCommand::new("gio")
        .arg("trash")
        .arg("--")
        .args(files.iter().map(|f| f.to_string_lossy().into_owned()))
        .build()
        .output()
        .map_err(|_| "the `gio` command is needed to move files to the trash".to_string())?;
    if done.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&done.stderr).trim().to_string())
    }
}

#[tauri::command(async)]
pub fn get_attachments(
    state: State<'_, AppState>,
    project: String,
    id: String,
) -> Result<Vec<Attachment>, String> {
    state
        .sessions
        .attachments(&project, &SessionId(id))
        .map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn get_pasted_image(
    state: State<'_, AppState>,
    project: String,
    id: String,
    number: u32,
) -> Result<Option<PastedImage>, String> {
    state
        .sessions
        .pasted_image(&project, &SessionId(id), number)
        .map_err(|e| e.to_string())
}
