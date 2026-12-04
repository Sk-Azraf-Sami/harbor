//! Live status of running sessions. Claude Code runs `harbor hook <event>` through Harbor's plugin;
//! each call leaves one small file per session, which the window reads. No socket, no daemon.

pub mod setup;
mod status;

pub use status::{read_status, record_status, run_statusline};

use std::{
    fs,
    path::{Path, PathBuf},
};

use harbor_domain::{LiveState, LiveStatus};
use serde::Deserialize;

/// A session that said "running" this long ago and nothing since has most likely crashed.
const RUNNING_STALE_SECS: u64 = 6 * 60 * 60;
const STALE_SECS: u64 = 24 * 60 * 60;
const MAX_MESSAGE_CHARS: usize = 300;

/// The same folder for the app and for hooks, also when the app is sandboxed and the hook is not.
/// Where the status line's reports are kept, beside the live states.
pub fn status_dir() -> PathBuf {
    default_dir().with_file_name("status")
}

pub fn default_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state/harbor/live")
}

/// The part of Claude Code's hook input Harbor uses. Tool inputs and prompts are never read.
#[derive(Deserialize, Default)]
#[serde(default)]
struct Payload {
    session_id: String,
    cwd: Option<String>,
    message: Option<String>,
}

pub(crate) fn is_plain(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// Records one hook event. Unknown events and unusable input are ignored: a hook must never get in Claude's way.
pub fn record(dir: &Path, event: &str, payload: &str, now: u64) -> std::io::Result<()> {
    let payload: Payload = serde_json::from_str(payload).unwrap_or_default();
    if !is_plain(&payload.session_id) {
        return Ok(());
    }
    let file = dir.join(format!("{}.json", payload.session_id));
    let state = match event {
        "UserPromptSubmit" | "PostToolUse" => LiveState::Running,
        "Notification" => LiveState::Waiting,
        "Stop" => LiveState::Done,
        "SessionEnd" => {
            let _ = fs::remove_file(file);
            return Ok(());
        }
        _ => return Ok(()),
    };
    let status = LiveStatus {
        session_id: payload.session_id,
        state,
        message: payload
            .message
            .filter(|_| state == LiveState::Waiting)
            .map(|m| m.chars().take(MAX_MESSAGE_CHARS).collect()),
        cwd: payload.cwd,
        updated_unix: now,
    };
    fs::create_dir_all(dir)?;
    // Written beside the target and renamed, so a reader never sees half a file.
    let draft = file.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&draft, serde_json::to_vec(&status)?)?;
    fs::rename(draft, file)
}

/// Every session with a fresh status, newest first. Old files are removed on the way.
pub fn read_all(dir: &Path, now: u64) -> Vec<LiveStatus> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for path in entries.flatten().map(|e| e.path()) {
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let status = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<LiveStatus>(&bytes).ok());
        let Some(status) = status else { continue };
        let age = now.saturating_sub(status.updated_unix);
        let limit = match status.state {
            LiveState::Running => RUNNING_STALE_SECS,
            _ => STALE_SECS,
        };
        if age > limit {
            let _ = fs::remove_file(&path);
        } else {
            found.push(status);
        }
    }
    found.sort_by_key(|s| std::cmp::Reverse(s.updated_unix));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("harbor-hooks-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_session_moves_through_its_states_and_leaves_on_end() {
        let dir = dir("states");
        let input = r#"{"session_id":"abc-1","cwd":"/work","tool_input":{"command":"secret"}}"#;
        record(&dir, "UserPromptSubmit", input, 100).unwrap();
        assert_eq!(read_all(&dir, 100)[0].state, LiveState::Running);

        let ask = r#"{"session_id":"abc-1","message":"Claude needs your permission to use Bash"}"#;
        record(&dir, "Notification", ask, 110).unwrap();
        let waiting = &read_all(&dir, 110)[0];
        assert_eq!(waiting.state, LiveState::Waiting);
        assert_eq!(
            waiting.message.as_deref(),
            Some("Claude needs your permission to use Bash")
        );

        record(&dir, "PostToolUse", input, 120).unwrap();
        record(&dir, "Stop", input, 130).unwrap();
        let done = read_all(&dir, 130);
        assert_eq!(
            (done.len(), done[0].state, done[0].message.clone()),
            (1, LiveState::Done, None)
        );
        assert!(!fs::read_to_string(dir.join("abc-1.json"))
            .unwrap()
            .contains("secret"));

        record(&dir, "SessionEnd", input, 140).unwrap();
        assert!(read_all(&dir, 140).is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn bad_input_is_ignored_and_stale_files_are_cleared() {
        let dir = dir("stale");
        for (event, input) in [
            ("Stop", "not json"),
            ("Stop", r#"{"session_id":"../../etc"}"#),
            ("Unknown", r#"{"session_id":"ok"}"#),
        ] {
            record(&dir, event, input, 1).unwrap();
        }
        assert!(read_all(&dir, 1).is_empty());

        record(&dir, "UserPromptSubmit", r#"{"session_id":"old"}"#, 1_000).unwrap();
        record(&dir, "Stop", r#"{"session_id":"kept"}"#, 1_000).unwrap();
        let later = 1_000 + RUNNING_STALE_SECS + 1;
        let ids: Vec<_> = read_all(&dir, later)
            .into_iter()
            .map(|s| s.session_id)
            .collect();
        assert_eq!(ids, ["kept"]);
        assert!(!dir.join("old.json").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
