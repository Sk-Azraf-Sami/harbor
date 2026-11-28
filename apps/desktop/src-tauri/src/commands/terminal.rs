use std::path::PathBuf;

use harbor_app::{ports::Git, Launch, NewSession};
use harbor_domain::SessionId;
use harbor_pty::{locate, Event, Spawn, TerminalId};
use serde::Serialize;
use tauri::{ipc::Channel, State};

use crate::state::AppState;

#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum TerminalEvent {
    Output { bytes: Vec<u8> },
    Exit,
}

fn start(state: &AppState, spawn: Spawn, events: Channel<TerminalEvent>) -> Result<u64, String> {
    let terminal = state.terminals.spawn(spawn, move |event| {
        let message = match event {
            Event::Output(bytes) => TerminalEvent::Output { bytes },
            Event::Exit => TerminalEvent::Exit,
        };
        // The window may already be gone; there is nobody left to tell.
        let _ = events.send(message);
    });
    terminal.map(|t| t.0).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn resume_session(
    state: State<'_, AppState>,
    project: String,
    id: String,
    cols: u16,
    rows: u16,
    events: Channel<TerminalEvent>,
) -> Result<u64, String> {
    let session = state
        .sessions
        .find(&project, &SessionId(id))
        .map_err(|e| e.to_string())?;
    let launch = Launch::resume(&session);
    let program =
        locate(&launch.program).map_or(launch.program, |p| p.to_string_lossy().into_owned());
    let spawn = Spawn {
        program,
        args: launch.args,
        cwd: launch.cwd.map(Into::into),
        cols,
        rows,
    };
    start(&state, spawn, events)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSessionForm {
    cwd: String,
    model: Option<String>,
    prompt: Option<String>,
    add_dirs: Vec<String>,
    worktree_branch: Option<String>,
}

#[tauri::command]
pub fn start_session(
    state: State<'_, AppState>,
    form: NewSessionForm,
    cols: u16,
    rows: u16,
    events: Channel<TerminalEvent>,
) -> Result<u64, String> {
    let mut folder = PathBuf::from(&form.cwd);
    if !folder.is_dir() {
        return Err(format!("{} is not a folder", form.cwd));
    }
    if let Some(branch) = form.worktree_branch.filter(|b| !b.trim().is_empty()) {
        folder = state
            .git
            .add_worktree(&folder, branch.trim())
            .map_err(|e| e.to_string())?;
    }
    let launch = Launch::start(NewSession {
        cwd: folder.to_string_lossy().into_owned(),
        model: form.model,
        prompt: form.prompt,
        add_dirs: form.add_dirs,
    });
    let program =
        locate(&launch.program).map_or(launch.program, |p| p.to_string_lossy().into_owned());
    let spawn = Spawn {
        program,
        args: launch.args,
        cwd: launch.cwd.map(Into::into),
        cols,
        rows,
    };
    start(&state, spawn, events)
}

#[tauri::command]
pub fn open_shell(
    state: State<'_, AppState>,
    cwd: Option<String>,
    cols: u16,
    rows: u16,
    events: Channel<TerminalEvent>,
) -> Result<u64, String> {
    let program = std::env::var("SHELL").unwrap_or_else(|_| "sh".into());
    let cwd = cwd
        .map(PathBuf::from)
        .filter(|folder| folder.is_dir())
        .or_else(|| std::env::var_os("HOME").map(Into::into));
    start(
        &state,
        Spawn {
            program,
            args: Vec::new(),
            cwd,
            cols,
            rows,
        },
        events,
    )
}

#[tauri::command]
pub fn terminal_write(
    state: State<'_, AppState>,
    terminal: u64,
    data: String,
) -> Result<(), String> {
    state
        .terminals
        .write(TerminalId(terminal), data.as_bytes())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn terminal_resize(
    state: State<'_, AppState>,
    terminal: u64,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    state
        .terminals
        .resize(TerminalId(terminal), cols, rows)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn terminal_close(state: State<'_, AppState>, terminal: u64) {
    state.terminals.close(TerminalId(terminal));
}
