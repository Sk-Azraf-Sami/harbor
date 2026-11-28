use std::fmt::Write;

use harbor_domain::{Role, Session, Turn};

/// A transcript as Markdown: a short header, then one section per turn.
pub fn to_markdown(session: &Session, turns: &[Turn]) -> String {
    let details = &session.details;
    let mut out = format!(
        "# {}\n\n",
        details.title.as_deref().unwrap_or("Untitled session")
    );
    let facts = [
        ("Folder", details.cwd.as_deref()),
        ("Branch", details.git_branch.as_deref()),
        ("Model", details.model.as_deref()),
        ("Session", Some(session.id.0.as_str())),
    ];
    for (label, value) in facts {
        if let Some(value) = value {
            let _ = writeln!(out, "- {label}: `{value}`");
        }
    }
    for turn in turns {
        let who = match turn.role {
            Role::User => "You",
            Role::Assistant => "Claude",
        };
        let _ = write!(out, "\n## {who}\n\n");
        if !turn.text.trim().is_empty() {
            let _ = writeln!(out, "{}", turn.text.trim());
        }
        if !turn.tools.is_empty() {
            let _ = writeln!(out, "\n_Tools used: {}_", turn.tools.join(", "));
        }
    }
    out
}

/// A file name safe on any filesystem, built from the title. Never empty.
pub fn file_stem(session: &Session) -> String {
    let title = session.details.title.as_deref().unwrap_or("");
    let mut stem = String::new();
    for c in title.chars().take(60) {
        if c.is_alphanumeric() {
            stem.extend(c.to_lowercase());
        } else if !stem.ends_with('-') && !stem.is_empty() {
            stem.push('-');
        }
    }
    let stem = stem.trim_end_matches('-');
    let short_id: String = session.id.0.chars().take(8).collect();
    if stem.is_empty() {
        format!("session-{short_id}")
    } else {
        format!("{stem}-{short_id}")
    }
}

#[cfg(test)]
mod tests {
    use harbor_domain::{SessionDetails, SessionId};

    use super::*;

    fn session(title: Option<&str>) -> Session {
        Session {
            id: SessionId("0123456789abcdef".into()),
            project: "p".into(),
            updated_unix: None,
            pinned: false,
            archived: false,
            renamed: false,
            folder_id: None,
            details: SessionDetails {
                title: title.map(Into::into),
                cwd: Some("/work/api".into()),
                ..SessionDetails::default()
            },
        }
    }

    #[test]
    fn writes_a_header_and_one_section_per_turn() {
        let turns = [
            Turn {
                role: Role::User,
                text: "fix the bug\n".into(),
                tools: Vec::new(),
            },
            Turn {
                role: Role::Assistant,
                text: String::new(),
                tools: vec!["Read".into(), "Edit".into()],
            },
        ];
        let text = to_markdown(&session(Some("Fix login")), &turns);
        assert_eq!(
            text,
            "# Fix login\n\n- Folder: `/work/api`\n- Session: `0123456789abcdef`\n\n## You\n\nfix the bug\n\n## Claude\n\n\n_Tools used: Read, Edit_\n"
        );
    }

    #[test]
    fn file_names_are_plain_and_never_empty() {
        assert_eq!(
            file_stem(&session(Some("Fix: ../login & café!"))),
            "fix-login-café-01234567"
        );
        assert_eq!(file_stem(&session(None)), "session-01234567");
        assert_eq!(file_stem(&session(Some("///"))), "session-01234567");
    }
}
