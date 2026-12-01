use std::fmt::Write;

use harbor_domain::{Role, Session, Turn};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Markdown,
    Json,
    Html,
}

impl ExportFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Markdown => "md",
            Self::Json => "json",
            Self::Html => "html",
        }
    }
}

pub fn export(format: ExportFormat, session: &Session, turns: &[Turn]) -> String {
    let text = match format {
        ExportFormat::Markdown => to_markdown(session, turns),
        ExportFormat::Json => to_json(session, turns),
        ExportFormat::Html => to_html(session, turns),
    };
    // A NUL from a transcript makes editors and search tools treat the whole file as binary.
    text.replace('\0', "")
}

fn who(role: Role) -> &'static str {
    match role {
        Role::User => "You",
        Role::Assistant => "Claude",
    }
}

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
        let _ = write!(out, "\n## {}\n\n", who(turn.role));
        if !turn.text.trim().is_empty() {
            let _ = writeln!(out, "{}", turn.text.trim());
        }
        if !turn.tools.is_empty() {
            let _ = writeln!(out, "\n_Tools used: {}_", turn.tools.join(", "));
        }
    }
    out
}

fn to_json(session: &Session, turns: &[Turn]) -> String {
    #[derive(Serialize)]
    struct Export<'a> {
        session: &'a Session,
        turns: &'a [Turn],
    }
    serde_json::to_string_pretty(&Export { session, turns }).unwrap_or_default()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// One self-contained page with no scripts. All transcript text is escaped.
fn to_html(session: &Session, turns: &[Turn]) -> String {
    let details = &session.details;
    let title = escape(details.title.as_deref().unwrap_or("Untitled session"));
    let mut out = format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>{title}</title>\n<style>{STYLE}</style>\n</head>\n<body>\n<h1>{title}</h1>\n<p class=\"facts\">"
    );
    let facts = [
        details.cwd.as_deref(),
        details.git_branch.as_deref(),
        details.model.as_deref(),
        Some(session.id.0.as_str()),
    ];
    let facts: Vec<_> = facts.into_iter().flatten().map(escape).collect();
    let _ = writeln!(out, "{}</p>", facts.join(" · "));
    for turn in turns {
        let class = match turn.role {
            Role::User => "you",
            Role::Assistant => "claude",
        };
        let _ = writeln!(
            out,
            "<section class=\"{class}\">\n<h2>{}</h2>\n<pre>{}</pre>",
            who(turn.role),
            escape(turn.text.trim())
        );
        if !turn.tools.is_empty() {
            let _ = writeln!(
                out,
                "<p class=\"tools\">Tools used: {}</p>",
                escape(&turn.tools.join(", "))
            );
        }
        out.push_str("</section>\n");
    }
    out.push_str("</body>\n</html>\n");
    out
}

const STYLE: &str = "body{max-width:820px;margin:32px auto;padding:0 16px;font:15px/1.6 system-ui,sans-serif;color:#1c1d22}h1{font-size:22px}h2{margin:0 0 4px;font-size:13px;color:#666}.facts,.tools{font:12px ui-monospace,monospace;color:#666}section{margin:18px 0;padding:12px 14px;border:1px solid #ddd;border-radius:8px}.you{background:#f5f5fb}pre{margin:0;white-space:pre-wrap;overflow-wrap:anywhere;font:inherit}";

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
    fn html_escapes_everything_from_the_transcript() {
        let turns = [Turn {
            role: Role::User,
            text: "<script>alert(\"x\")</script> & more".into(),
            tools: vec!["<b>".into()],
        }];
        let page = export(ExportFormat::Html, &session(Some("a <i>title</i>")), &turns);
        assert!(!page.contains("<script>") && !page.contains("<i>") && !page.contains("<b>"));
        assert!(page.contains("&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt; &amp; more"));
        assert!(page.contains("<title>a &lt;i&gt;title&lt;/i&gt;</title>"));
    }

    #[test]
    fn json_holds_the_session_and_its_turns() {
        let turns = [Turn {
            role: Role::Assistant,
            text: "done".into(),
            tools: Vec::new(),
        }];
        let value: serde_json::Value =
            serde_json::from_str(&export(ExportFormat::Json, &session(Some("T")), &turns)).unwrap();
        assert_eq!(value["session"]["title"], "T");
        assert_eq!(value["turns"][0]["role"], "assistant");
    }

    #[test]
    fn no_format_lets_a_nul_through() {
        let turns = [Turn {
            role: Role::Assistant,
            text: "before\0after".into(),
            tools: Vec::new(),
        }];
        for format in [ExportFormat::Markdown, ExportFormat::Html] {
            let text = export(format, &session(Some("T")), &turns);
            assert!(!text.contains('\0') && text.contains("beforeafter"));
        }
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
