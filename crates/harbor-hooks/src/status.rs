//! What Claude Code tells its status line command: the plan's usage limits and the real context window.
//! `harbor statusline` saves the parts Harbor shows and then runs the user's own status line command.

use std::{fs, path::Path};

use harbor_domain::{LiveContext, PlanStatus, PlanWindow};
use serde_json::Value;

use crate::is_plain;

/// Limits older than this are from a session that ended long ago and say little about now.
const LIMITS_STALE_SECS: u64 = 6 * 60 * 60;
const CONTEXT_STALE_SECS: u64 = 24 * 60 * 60;
const LIMITS_FILE: &str = "limits.json";

fn write(file: &Path, value: &impl serde::Serialize) -> std::io::Result<()> {
    // Written beside the target and renamed, so a reader never sees half a file.
    let draft = file.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&draft, serde_json::to_vec(value)?)?;
    fs::rename(draft, file)
}

/// Saves the limits and the session's context from one status line update. Anything else in the input,
/// such as the folder or the cost, is left alone. Unusable input is ignored.
pub fn record_status(dir: &Path, input: &str, now: u64) -> std::io::Result<()> {
    let Ok(input) = serde_json::from_str::<Value>(input) else {
        return Ok(());
    };
    fs::create_dir_all(dir)?;

    // Every window Claude Code sends is kept under its own name, so one added later shows up by itself.
    let windows: Vec<PlanWindow> = input["rate_limits"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(name, window)| {
            Some(PlanWindow {
                name: name.clone(),
                used_percent: window["used_percentage"].as_f64()?,
                resets_at: window["resets_at"].as_u64(),
            })
        })
        .collect();
    if !windows.is_empty() {
        let status = PlanStatus {
            windows,
            updated_unix: Some(now),
            contexts: Vec::new(),
        };
        write(&dir.join(LIMITS_FILE), &status)?;
    }

    let session_id = input["session_id"].as_str().unwrap_or_default();
    let context = &input["context_window"];
    if let (true, Some(size), Some(used_percent)) = (
        is_plain(session_id),
        context["context_window_size"].as_u64(),
        context["used_percentage"].as_f64(),
    ) {
        let context = LiveContext {
            session_id: session_id.into(),
            size,
            used_percent,
            updated_unix: now,
        };
        write(&dir.join(format!("context-{session_id}.json")), &context)?;
    }
    Ok(())
}

/// The whole of `harbor statusline`: save what Harbor shows, then run the user's own status line command
/// on the same input and let its output through untouched. Returns the exit code to end with.
pub fn run_statusline(args: &[String], now: u64) -> i32 {
    use std::io::{Read, Write};
    use std::process::{Command, Stdio};

    const MAX_INPUT_BYTES: u64 = 1 << 20;
    let mut input = String::new();
    let _ = std::io::stdin()
        .take(MAX_INPUT_BYTES)
        .read_to_string(&mut input);
    // Saving must never get in the way of the status line itself.
    let _ = record_status(&crate::status_dir(), &input, now);

    let [flag, command] = args else { return 0 };
    if flag != "--sh" {
        return 0;
    }
    let Ok(mut child) = Command::new("sh")
        .args(["-c", command])
        .stdin(Stdio::piped())
        .spawn()
    else {
        return 0;
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input.as_bytes());
    }
    child.wait().ok().and_then(|s| s.code()).unwrap_or(0)
}

pub fn read_status(dir: &Path, now: u64) -> PlanStatus {
    let fresh = |at: u64, limit: u64| now.saturating_sub(at) <= limit;
    let mut status = fs::read(dir.join(LIMITS_FILE))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<PlanStatus>(&bytes).ok())
        .filter(|s| {
            s.updated_unix
                .is_some_and(|at| fresh(at, LIMITS_STALE_SECS))
        })
        .unwrap_or_default();
    // A window whose reset time has passed no longer describes anything.
    status
        .windows
        .retain(|w| w.resets_at.is_none_or(|at| at > now));

    for path in fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
    {
        let is_context = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("context-") && n.ends_with(".json"));
        if !is_context {
            continue;
        }
        match fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<LiveContext>(&bytes).ok())
        {
            Some(context) if fresh(context.updated_unix, CONTEXT_STALE_SECS) => {
                status.contexts.push(context);
            }
            _ => {
                let _ = fs::remove_file(&path);
            }
        }
    }
    status
        .contexts
        .sort_by(|a, b| a.session_id.cmp(&b.session_id));
    status
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"{"session_id":"abc-1","cwd":"/work","cost":{"total_cost_usd":1.5},
        "context_window":{"context_window_size":1000000,"used_percentage":32.5},
        "rate_limits":{"five_hour":{"used_percentage":62,"resets_at":5000},"seven_day":{"used_percentage":31.4,"resets_at":90000},"seven_day_special":{"used_percentage":9}}}"#;

    fn dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("harbor-status-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn keeps_every_window_and_the_session_context_and_nothing_else() {
        let dir = dir("keep");
        record_status(&dir, INPUT, 1000).unwrap();
        let status = read_status(&dir, 1010);
        let windows: Vec<_> = status
            .windows
            .iter()
            .map(|w| (w.name.as_str(), w.used_percent, w.resets_at))
            .collect();
        assert_eq!(
            windows,
            [
                ("five_hour", 62.0, Some(5000)),
                ("seven_day", 31.4, Some(90000)),
                ("seven_day_special", 9.0, None)
            ]
        );
        assert_eq!(status.contexts.len(), 1);
        assert_eq!(
            (status.contexts[0].size, status.contexts[0].used_percent),
            (1_000_000, 32.5)
        );
        let saved = fs::read_to_string(dir.join("limits.json")).unwrap()
            + &fs::read_to_string(dir.join("context-abc-1.json")).unwrap();
        assert!(!saved.contains("/work") && !saved.contains("cost"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn drops_what_is_out_of_date_and_survives_bad_input() {
        let dir = dir("stale");
        record_status(&dir, "not json", 1).unwrap();
        record_status(&dir, r#"{"session_id":"../x","context_window":{"context_window_size":1,"used_percentage":1}}"#, 1).unwrap();
        assert_eq!(read_status(&dir, 1), PlanStatus::default());

        record_status(&dir, INPUT, 1000).unwrap();
        // The five-hour window has reset; the others still stand.
        let later = read_status(&dir, 6000);
        assert_eq!(later.windows.len(), 2);
        // An update with no limits, as before a session's first reply, does not wipe the ones already known.
        record_status(&dir, r#"{"session_id":"abc-1"}"#, 6000).unwrap();
        assert_eq!(read_status(&dir, 6000).windows.len(), 2);

        let much_later = read_status(&dir, 1000 + CONTEXT_STALE_SECS + 1);
        assert!(much_later.windows.is_empty() && much_later.contexts.is_empty());
        assert!(!dir.join("context-abc-1.json").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
