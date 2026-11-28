use harbor_domain::Session;

/// A program to start in a terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: Option<String>,
}

/// What the user chose in the New session dialog.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NewSession {
    pub cwd: String,
    pub model: Option<String>,
    pub prompt: Option<String>,
    pub add_dirs: Vec<String>,
}

impl Launch {
    pub fn start(new: NewSession) -> Self {
        let mut args = Vec::new();
        if let Some(model) = new.model.filter(|m| !m.trim().is_empty()) {
            args.extend(["--model".to_string(), model]);
        }
        for dir in new.add_dirs.into_iter().filter(|d| !d.trim().is_empty()) {
            args.extend(["--add-dir".to_string(), dir]);
        }
        if let Some(prompt) = new.prompt.filter(|p| !p.trim().is_empty()) {
            // A prompt that starts with a dash would be read as a flag, so only then is `--` put before it.
            if prompt.starts_with('-') {
                args.push("--".to_string());
            }
            args.push(prompt);
        }
        Self {
            program: "claude".into(),
            args,
            cwd: Some(new.cwd),
        }
    }

    /// Claude Code looks sessions up by the folder it is started in, so the session's own folder is required.
    pub fn resume(session: &Session) -> Self {
        Self {
            program: "claude".into(),
            args: vec!["--resume".into(), session.id.0.clone()],
            cwd: session.details.cwd.clone(),
        }
    }

    /// Continues from a copy: Claude Code writes a new session and leaves the original as it is.
    pub fn fork(session: &Session) -> Self {
        let mut launch = Self::resume(session);
        launch.args.push("--fork-session".into());
        launch
    }
}

#[cfg(test)]
mod tests {
    use harbor_domain::{SessionDetails, SessionId};

    use super::*;

    #[test]
    fn start_builds_flags_in_a_fixed_order_and_skips_blanks() {
        let launch = Launch::start(NewSession {
            cwd: "/home/me/app".into(),
            model: Some("opus".into()),
            prompt: Some("--help me fix this".into()),
            add_dirs: vec!["../shared".into(), "  ".into()],
        });
        assert_eq!(
            launch.args,
            [
                "--model",
                "opus",
                "--add-dir",
                "../shared",
                "--",
                "--help me fix this"
            ]
        );
        assert_eq!(launch.cwd.as_deref(), Some("/home/me/app"));

        let plain = Launch::start(NewSession {
            cwd: "/x".into(),
            prompt: Some("fix the bug".into()),
            ..Default::default()
        });
        assert_eq!(plain.args, ["fix the bug"]);

        let bare = Launch::start(NewSession {
            cwd: "/x".into(),
            model: Some(String::new()),
            ..Default::default()
        });
        assert!(bare.args.is_empty());
    }

    #[test]
    fn resume_runs_claude_in_the_session_folder() {
        let session = Session {
            id: SessionId("abc".into()),
            project: "-home-me-app".into(),
            updated_unix: None,
            pinned: false,
            archived: false,
            renamed: false,
            folder_id: None,
            details: SessionDetails {
                cwd: Some("/home/me/app".into()),
                ..Default::default()
            },
        };
        let launch = Launch::resume(&session);
        assert_eq!(launch.program, "claude");
        assert_eq!(launch.args, ["--resume", "abc"]);
        assert_eq!(launch.cwd.as_deref(), Some("/home/me/app"));
    }

    #[test]
    fn fork_resumes_with_the_fork_flag() {
        let session = Session {
            id: SessionId("abc".into()),
            project: "p".into(),
            updated_unix: None,
            pinned: false,
            archived: false,
            renamed: false,
            folder_id: None,
            details: SessionDetails {
                cwd: Some("/work".into()),
                ..SessionDetails::default()
            },
        };
        let launch = Launch::fork(&session);
        assert_eq!(launch.args, ["--resume", "abc", "--fork-session"]);
        assert_eq!(launch.cwd.as_deref(), Some("/work"));
    }
}
