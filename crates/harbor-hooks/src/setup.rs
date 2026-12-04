//! Puts `harbor statusline` in front of the user's own status line command in Claude Code's settings,
//! and takes it out again. This is the only place Harbor writes to Claude Code's settings, and only
//! when the user turns the feature on or off.

use serde_json::{json, Value};

/// Marks a command as one Harbor wrote, so it is never wrapped twice and can be recognised to undo.
const MARK: &str = " statusline";

#[derive(Debug, PartialEq, Eq)]
pub enum SetupError {
    /// The settings file is not a JSON object.
    NotSettings,
    /// The status line is of a kind Harbor does not know how to wrap.
    UnknownKind,
}

impl std::fmt::Display for SetupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotSettings => "Claude Code's settings file could not be read as settings",
            Self::UnknownKind => "the status line in Claude Code's settings is not a command, so Harbor cannot wrap it",
        })
    }
}

/// Single quotes keep any command as one word for the shell that will run it.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// The command Harbor writes: its own binary, then the user's command for it to run afterwards.
pub fn wrapped_command(harbor: &str, original: Option<&str>) -> String {
    match original {
        Some(original) => format!("{}{MARK} --sh {}", quoted(harbor), quoted(original)),
        None => format!("{}{MARK}", quoted(harbor)),
    }
}

pub fn is_enabled(settings: &str) -> bool {
    serde_json::from_str::<Value>(settings)
        .ok()
        .and_then(|s| s["statusLine"]["command"].as_str().map(is_ours))
        .unwrap_or(false)
}

fn is_ours(command: &str) -> bool {
    command.contains(&format!("{MARK} --sh ")) || command.ends_with(MARK)
}

fn pretty(settings: &Value) -> String {
    let mut text = serde_json::to_string_pretty(settings).unwrap_or_default();
    text.push('\n');
    text
}

/// Returns the new settings text and the status line as it was, to be kept for turning this off again.
/// Settings that already have Harbor's command come back unchanged, with no original.
pub fn enable(settings: &str, harbor: &str) -> Result<(String, Option<Value>), SetupError> {
    let mut parsed: Value = if settings.trim().is_empty() {
        json!({})
    } else {
        serde_json::from_str(settings).map_err(|_| SetupError::NotSettings)?
    };
    let root = parsed.as_object_mut().ok_or(SetupError::NotSettings)?;
    let original = root.get("statusLine").cloned().filter(|v| !v.is_null());
    let command = match &original {
        None => None,
        Some(line) => {
            let command = line["command"].as_str().ok_or(SetupError::UnknownKind)?;
            if line["type"] != "command" {
                return Err(SetupError::UnknownKind);
            }
            if is_ours(command) {
                return Ok((settings.to_string(), None));
            }
            Some(command.to_string())
        }
    };
    let mut line = original
        .clone()
        .unwrap_or_else(|| json!({ "type": "command" }));
    line["command"] = Value::String(wrapped_command(harbor, command.as_deref()));
    root.insert("statusLine".into(), line);
    // `Null` records "there was no status line", which is different from "nothing was recorded".
    Ok((pretty(&parsed), Some(original.unwrap_or(Value::Null))))
}

/// Puts the status line back as it was. Settings whose status line is no longer Harbor's, because the
/// user changed it since, are left exactly as they are.
pub fn disable(settings: &str, original: &Value) -> Result<String, SetupError> {
    let mut parsed: Value = serde_json::from_str(settings).map_err(|_| SetupError::NotSettings)?;
    if !parsed["statusLine"]["command"]
        .as_str()
        .is_some_and(is_ours)
    {
        return Ok(settings.to_string());
    }
    let root = parsed.as_object_mut().ok_or(SetupError::NotSettings)?;
    if original.is_null() {
        root.shift_remove("statusLine");
    } else {
        root.insert("statusLine".into(), original.clone());
    }
    Ok(pretty(&parsed))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WITH_LINE: &str = "{\n  \"model\": \"opus\",\n  \"statusLine\": {\n    \"type\": \"command\",\n    \"command\": \"bash \\\"/home/me/it's mine.sh\\\"\",\n    \"padding\": 0\n  },\n  \"theme\": \"dark\"\n}\n";

    #[test]
    fn wraps_the_users_command_and_puts_it_back_exactly() {
        let (on, original) = enable(WITH_LINE, "/usr/bin/harbor").unwrap();
        let parsed: Value = serde_json::from_str(&on).unwrap();
        assert_eq!(
            parsed["statusLine"]["command"],
            r#"'/usr/bin/harbor' statusline --sh 'bash "/home/me/it'\''s mine.sh"'"#
        );
        assert_eq!(parsed["statusLine"]["padding"], 0);
        assert!(is_enabled(&on) && !is_enabled(WITH_LINE));
        // Key order survives, so the file does not look rewritten.
        assert!(on.find("\"model\"").unwrap() < on.find("\"statusLine\"").unwrap());
        assert!(on.find("\"statusLine\"").unwrap() < on.find("\"theme\"").unwrap());
        assert_eq!(disable(&on, &original.unwrap()).unwrap(), WITH_LINE);
    }

    #[test]
    fn adds_a_status_line_where_there_was_none_and_removes_it_again() {
        let before = "{\n  \"theme\": \"dark\"\n}\n";
        let (on, original) = enable(before, "/usr/bin/harbor").unwrap();
        assert!(on.contains("'/usr/bin/harbor' statusline\""));
        assert_eq!(original, Some(Value::Null));
        assert_eq!(disable(&on, &Value::Null).unwrap(), before);
        assert!(enable("", "/usr/bin/harbor")
            .unwrap()
            .0
            .contains("statusline"));
    }

    #[test]
    fn never_wraps_twice_and_never_undoes_what_it_did_not_do() {
        let (on, _) = enable(WITH_LINE, "/usr/bin/harbor").unwrap();
        assert_eq!(enable(&on, "/usr/bin/harbor").unwrap(), (on.clone(), None));
        // The user replaced the status line after turning the feature on: turning it off touches nothing.
        assert_eq!(disable(WITH_LINE, &Value::Null).unwrap(), WITH_LINE);
        assert_eq!(enable("[1]", "h"), Err(SetupError::NotSettings));
        assert_eq!(
            enable(r#"{"statusLine":{"type":"other"}}"#, "h"),
            Err(SetupError::UnknownKind)
        );
    }
}
