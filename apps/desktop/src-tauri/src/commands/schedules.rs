use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use harbor_app::ports::Schedules;
use harbor_domain::Schedule;
use tauri::State;

use crate::state::AppState;

const MAX_PROMPT_CHARS: usize = 20_000;

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[tauri::command]
pub fn list_schedules(state: State<'_, AppState>) -> Result<Vec<Schedule>, String> {
    state.schedules.list().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_schedule(
    state: State<'_, AppState>,
    mut schedule: Schedule,
) -> Result<Schedule, String> {
    schedule.name = schedule.name.trim().chars().take(80).collect();
    schedule.cwd = schedule.cwd.trim().into();
    if schedule.name.is_empty() {
        return Err("Give the schedule a name.".into());
    }
    if !Path::new(&schedule.cwd).is_absolute() || !Path::new(&schedule.cwd).is_dir() {
        return Err(format!("{} is not a folder", schedule.cwd));
    }
    if schedule.prompt.trim().is_empty() {
        return Err("A schedule needs a prompt to start with.".into());
    }
    if schedule.prompt.chars().count() > MAX_PROMPT_CHARS {
        return Err("That prompt is too long.".into());
    }
    state.schedules.save(&schedule).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_schedule(state: State<'_, AppState>, id: u32) -> Result<(), String> {
    state.schedules.delete(id).map_err(|e| e.to_string())
}

/// The schedules whose time has come. The window opens a terminal tab for each.
#[tauri::command]
pub fn take_due_schedules(state: State<'_, AppState>) -> Result<Vec<Schedule>, String> {
    harbor_scheduler::take_due(&state.schedules, now()).map_err(|e| e.to_string())
}
