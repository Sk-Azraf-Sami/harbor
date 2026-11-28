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
    detach(Command::new(program).args(launch.args))
}

/// Starts a program that outlives this call, with nothing attached to it.
fn detach(command: &mut Command) -> Result<(), String> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    // Waiting for it keeps a finished process from lingering as a zombie.
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Terminal programs to try, in order, with the flag each needs to start in a given folder.
const TERMINALS: &[(&str, &[&str])] = &[
    ("ptyxis", &["--new-window", "--working-directory"]),
    ("kgx", &["--working-directory"]),
    ("gnome-terminal", &["--working-directory"]),
    ("konsole", &["--workdir"]),
    ("xfce4-terminal", &["--working-directory"]),
    ("alacritty", &["--working-directory"]),
    ("kitty", &["--directory"]),
    ("xterm", &[]),
];

/// Opens the system's own terminal in the session's folder. Nothing is run in it.
#[tauri::command(async)]
pub fn open_external_terminal(
    state: State<'_, AppState>,
    project: String,
    id: String,
) -> Result<(), String> {
    let session = state
        .sessions
        .find(&project, &SessionId(id))
        .map_err(|e| e.to_string())?;
    let folder = PathBuf::from(session.details.cwd.ok_or("this session has no folder")?);
    if !folder.is_dir() {
        return Err(format!("{} is no longer there", folder.display()));
    }
    let (program, flags) = TERMINALS
        .iter()
        .find_map(|(name, flags)| locate(name).map(|path| (path, flags)))
        .ok_or("no terminal program was found")?;
    let mut command = Command::new(program);
    command.current_dir(&folder).args(*flags);
    if !flags.is_empty() {
        command.arg(&folder);
    }
    detach(&mut command)
}
