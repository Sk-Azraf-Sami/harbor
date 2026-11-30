use std::{path::PathBuf, process::Stdio};

use harbor_app::{Editor, Launch};
use harbor_domain::{LiveStatus, SessionId};
use harbor_host::HostCommand;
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
    detach(HostCommand::new(program.to_string_lossy()).args(launch.args))
}

/// Starts a program that outlives this call, with nothing attached to it.
fn detach(command: HostCommand) -> Result<(), String> {
    let mut child = command
        .build()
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
    let mut command = HostCommand::new(program.to_string_lossy())
        .cwd(&folder)
        .args(flags.iter().copied());
    if !flags.is_empty() {
        command = command.arg(folder.to_string_lossy());
    }
    detach(command)
}

fn scripts_dir() -> PathBuf {
    harbor_store::default_path().with_file_name("scripts")
}

fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// Tells a user's command which session it is running for.
fn with_context(
    mut command: HostCommand,
    event: &str,
    session: Option<String>,
    cwd: Option<String>,
) -> Result<(), String> {
    command = command.env("HARBOR_EVENT", event);
    if let Some(session) = session {
        command = command.env("HARBOR_SESSION_ID", session);
    }
    if let Some(cwd) = cwd.filter(|c| PathBuf::from(c).is_dir()) {
        command = command.env("HARBOR_CWD", &cwd).cwd(cwd);
    }
    detach(command)
}

/// Runs a command the user typed into Settings, when a session's terminal starts or ends.
#[tauri::command(async)]
pub fn run_automation(
    command: String,
    event: String,
    session: Option<String>,
    cwd: Option<String>,
) -> Result<(), String> {
    if !matches!(event.as_str(), "start" | "end") {
        return Err("unknown event".into());
    }
    if command.trim().is_empty() {
        return Ok(());
    }
    with_context(
        HostCommand::new("sh").args(["-c", command.as_str()]),
        &event,
        session,
        cwd,
    )
}

/// Executable files in Harbor's scripts folder, by name.
#[tauri::command(async)]
pub fn list_scripts() -> Vec<String> {
    use std::os::unix::fs::PermissionsExt;

    let Ok(entries) = std::fs::read_dir(scripts_dir()) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|e| {
            e.metadata()
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| is_plain_name(name))
        .collect();
    names.sort();
    names
}

#[tauri::command(async)]
pub fn run_script(
    name: String,
    session: Option<String>,
    cwd: Option<String>,
) -> Result<(), String> {
    // Only a bare file name from the scripts folder is accepted, never a path.
    if !is_plain_name(&name) || !list_scripts().contains(&name) {
        return Err(format!("{name} is not a script in Harbor's scripts folder"));
    }
    with_context(
        HostCommand::new(scripts_dir().join(&name).to_string_lossy()),
        "script",
        session,
        cwd,
    )
}

/// What running sessions last reported through Harbor's Claude Code plugin. Empty without the plugin.
#[tauri::command]
pub fn get_live_status() -> Vec<LiveStatus> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    harbor_hooks::read_all(&harbor_hooks::default_dir(), now)
}

/// Shows a desktop notification through `notify-send`. Quietly does nothing where that is missing.
#[tauri::command(async)]
pub fn notify(title: String, body: String) {
    let short = |text: String, max: usize| text.chars().take(max).collect::<String>();
    let Some(program) = locate("notify-send") else {
        return;
    };
    // `--` ends the options, so a title that starts with a dash is still only a title.
    let _ = detach(
        HostCommand::new(program.to_string_lossy())
            .args(["--app-name=Harbor", "--icon=utilities-terminal", "--"])
            .arg(short(title, 80))
            .arg(short(body, 240)),
    );
}

const MAX_UI_STATE_BYTES: usize = 256 * 1024;

fn ui_state_file() -> PathBuf {
    harbor_store::default_path().with_file_name("ui-state.json")
}

/// How the window was left: open panels, folded sections, theme, tabs and settings.
#[tauri::command]
pub fn load_ui_state() -> Option<String> {
    let text = std::fs::read_to_string(ui_state_file()).ok()?;
    is_ui_state(&text).then_some(text)
}

/// Kept in a file of Harbor's own because the webview only writes its storage to disk now and then,
/// and loses recent changes when the app is stopped abruptly.
#[tauri::command]
pub fn save_ui_state(state: String) -> Result<(), String> {
    if !is_ui_state(&state) {
        return Err("not a valid window state".into());
    }
    let file = ui_state_file();
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    // Written beside the target and renamed, so a crash mid-write cannot leave half a file.
    let draft = file.with_extension("json.tmp");
    std::fs::write(&draft, state).map_err(|e| e.to_string())?;
    std::fs::rename(draft, file).map_err(|e| e.to_string())
}

fn is_ui_state(text: &str) -> bool {
    text.len() <= MAX_UI_STATE_BYTES
        && serde_json::from_str::<serde_json::Value>(text).is_ok_and(|v| v.is_object())
}

const MAX_URL_CHARS: usize = 2048;

/// Only web addresses, and nothing that could be read as an option by the program that opens them.
fn is_web_url(url: &str) -> bool {
    (url.starts_with("https://") || url.starts_with("http://"))
        && url.len() <= MAX_URL_CHARS
        && !url.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// Opens a link from a terminal or a transcript in the user's browser.
#[tauri::command(async)]
pub fn open_url(url: String) -> Result<(), String> {
    if !is_web_url(&url) {
        return Err("only http and https links can be opened".into());
    }
    detach(HostCommand::new("xdg-open").arg(url))
}

/// Shows the desktop's own folder chooser. `None` when the user cancels.
#[tauri::command(async)]
pub fn pick_folder(app: tauri::AppHandle, start: Option<String>) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;

    let mut dialog = app.dialog().file().set_title("Choose a project folder");
    if let Some(start) = start.map(PathBuf::from).filter(|p| p.is_dir()) {
        dialog = dialog.set_directory(start);
    }
    dialog
        .blocking_pick_folder()
        .and_then(|folder| folder.into_path().ok())
        .map(|path| path.to_string_lossy().into_owned())
}

/// What a typed folder path points at, so a form can say what is wrong before it is submitted.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderCheck {
    exists: bool,
    is_folder: bool,
    is_git: bool,
}

#[tauri::command]
pub fn check_folder(path: String) -> FolderCheck {
    let path = PathBuf::from(path);
    FolderCheck {
        exists: path.exists(),
        is_folder: path.is_dir(),
        is_git: path.join(".git").exists(),
    }
}

#[cfg(test)]
mod tests {
    use super::is_plain_name;

    #[test]
    fn window_state_must_be_a_json_object_of_sane_size() {
        assert!(super::is_ui_state(r#"{"harbor.layout":"{}"}"#));
        assert!(!super::is_ui_state("[1,2]"));
        assert!(!super::is_ui_state("not json"));
        assert!(!super::is_ui_state(&format!(
            r#"{{"a":"{}"}}"#,
            "x".repeat(300_000)
        )));
    }

    #[test]
    fn only_plain_web_links_are_opened() {
        assert!(super::is_web_url("https://example.test/a?b=1&c=2#d"));
        assert!(super::is_web_url("http://localhost:3000/"));
        for bad in [
            "file:///etc/passwd",
            "javascript:alert(1)",
            "--help",
            "https://example.test/a b",
            "https://example.test/\n--flag",
            "ftp://example.test",
        ] {
            assert!(!super::is_web_url(bad), "{bad}");
        }
        assert!(!super::is_web_url(&format!(
            "https://example.test/{}",
            "a".repeat(3000)
        )));
    }

    #[test]
    fn script_names_cannot_be_paths() {
        assert!(is_plain_name("notify.sh"));
        assert!(is_plain_name("open-pr_2"));
        for bad in ["", "../x", "a/b", ".hidden", "a b", "x;y"] {
            assert!(!is_plain_name(bad), "{bad}");
        }
    }
}
