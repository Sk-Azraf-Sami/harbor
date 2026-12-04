use std::{fs, path::PathBuf};

use harbor_domain::PlanStatus;
use harbor_hooks::setup;
use harbor_pty::locate;
use serde::Serialize;
use serde_json::Value;

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

fn settings_file() -> PathBuf {
    home().join(".claude/settings.json")
}

/// The status line as it was before Harbor wrapped it, kept so turning the feature off restores it.
fn original_file() -> PathBuf {
    harbor_store::default_path().with_file_name("statusline-original.json")
}

/// The program the status line will run: the `harbor` command when installed, else this app itself,
/// which answers `statusline` the same way.
fn harbor_program() -> String {
    locate("harbor")
        .or_else(|| std::env::current_exe().ok())
        .map_or_else(|| "harbor".into(), |p| p.to_string_lossy().into_owned())
}

/// Written beside the target and renamed, so Claude Code never reads half a settings file.
fn write_whole(file: &PathBuf, text: &str) -> Result<(), String> {
    let draft = file.with_extension("json.harbor-tmp");
    fs::write(&draft, text).map_err(|e| e.to_string())?;
    fs::rename(&draft, file).map_err(|e| e.to_string())
}

/// What Claude Code last told the status line. Empty until the feature is on and a session has replied.
#[tauri::command]
pub fn get_plan_status() -> PlanStatus {
    harbor_hooks::read_status(&harbor_hooks::status_dir(), now())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanSetup {
    enabled: bool,
    /// The status line command as it is now, if there is one.
    current: Option<String>,
    /// What turning the feature on would write in its place.
    proposed: String,
    settings_file: PathBuf,
}

#[tauri::command(async)]
pub fn get_plan_setup() -> Result<PlanSetup, String> {
    let text = fs::read_to_string(settings_file()).unwrap_or_default();
    let current = serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|s| s["statusLine"]["command"].as_str().map(str::to_string));
    let enabled = setup::is_enabled(&text);
    let proposed =
        setup::wrapped_command(&harbor_program(), current.as_deref().filter(|_| !enabled));
    Ok(PlanSetup {
        enabled,
        current,
        proposed,
        settings_file: settings_file(),
    })
}

/// Wraps or unwraps the status line in Claude Code's settings. Only ever called from the switch in
/// Settings, after the user has seen what will be written.
#[tauri::command(async)]
pub fn set_plan_setup(enabled: bool) -> Result<(), String> {
    let file = settings_file();
    let text = fs::read_to_string(&file).unwrap_or_default();
    if enabled {
        let (next, original) =
            setup::enable(&text, &harbor_program()).map_err(|e| e.to_string())?;
        let Some(original) = original else {
            return Ok(());
        };
        if let Some(folder) = original_file().parent() {
            fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        }
        // The original is saved first: if anything after this fails, nothing has been changed yet.
        fs::write(original_file(), original.to_string()).map_err(|e| e.to_string())?;
        if !text.is_empty() {
            fs::write(file.with_extension("json.harbor-backup"), &text)
                .map_err(|e| e.to_string())?;
        } else if let Some(folder) = file.parent() {
            fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        }
        write_whole(&file, &next)
    } else {
        let original = fs::read_to_string(original_file())
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .ok_or("Harbor has no record of the status line it replaced; put it back by hand from settings.json.harbor-backup")?;
        let next = setup::disable(&text, &original).map_err(|e| e.to_string())?;
        if next != text {
            write_whole(&file, &next)?;
        }
        let _ = fs::remove_file(original_file());
        Ok(())
    }
}
