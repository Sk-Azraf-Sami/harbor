use harbor_domain::Session;

/// A program to start in a terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: Option<String>,
}

impl Launch {
    /// Claude Code looks sessions up by the folder it is started in, so the session's own folder is required.
    pub fn resume(session: &Session) -> Self {
        Self {
            program: "claude".into(),
            args: vec!["--resume".into(), session.id.0.clone()],
            cwd: session.details.cwd.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use harbor_domain::{SessionDetails, SessionId};

    use super::*;

    #[test]
    fn resume_runs_claude_in_the_session_folder() {
        let session = Session {
            id: SessionId("abc".into()),
            project: "-home-me-app".into(),
            updated_unix: None,
            pinned: false,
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
}
