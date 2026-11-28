use std::{
    path::PathBuf,
    process::{Command, Stdio},
};

use harbor_app::{Editor, Launch};
use harbor_domain::SessionId;
use harbor_pty::locate;
use tauri::State;

use crate::state::{AppState, DataPaths};

#[tauri::command]
pub fn get_data_paths(state: State<'_, AppState>) -> DataPaths {
    state.paths.clone()
}

/// Opens the session's folder, or one file from it, in the chosen editor.
#[tauri::command(async)]
pub fn open_in_editor(
    state: State<'_, AppState>,
    editor: Editor,
    project: String,
    id: String,
    file: Option<String>,
) -> Result<(), String> {
    let session = state
        .sessions
        .find(&project, &SessionId(id))
        .map_err(|e| e.to_string())?;
    let folder = PathBuf::from(session.details.cwd.ok_or("this session has no folder")?);
    // `join` keeps an absolute file path as it is and puts a relative one under the folder.
    let path = file.map_or(folder.clone(), |file| folder.join(file));
    if !path.exists() {
        return Err(format!("{} is no longer there", path.display()));
    }
    let launch = Launch::editor(editor, &path).map_err(|e| e.to_string())?;
    let program = locate(&launch.program)
        .ok_or_else(|| format!("{} is not installed or not on PATH", launch.program))?;
    let mut child = Command::new(program)
        .args(launch.args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    // The launcher exits at once; waiting for it keeps a dead process from lingering.
    std::thread::spawn(move || child.wait());
    Ok(())
}
