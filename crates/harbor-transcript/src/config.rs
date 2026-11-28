use std::{fs, path::Path};

use harbor_domain::{ClaudeConfig, Hook, McpServer, MemoryScope, PermissionRule, Session};
use serde_json::Value;

const MAX_BYTES: u64 = 8 * 1024 * 1024;

fn read(path: &Path) -> Option<Value> {
    let small = fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() <= MAX_BYTES);
    small
        .then(|| fs::read_to_string(path).ok())
        .flatten()
        .and_then(|text| serde_json::from_str(&text).ok())
}

/// `claude_dir` is `~/.claude`; `~/.claude.json` sits beside it.
pub fn read_config(claude_dir: &Path, session: Option<&Session>) -> ClaudeConfig {
    let mut config = ClaudeConfig::default();
    let cwd = session.and_then(|s| s.details.cwd.as_deref());

    if let Some(settings) = read(&claude_dir.join("settings.json")) {
        add_settings(&mut config, MemoryScope::Central, &settings);
    }
    let state = claude_dir
        .parent()
        .and_then(|home| read(&home.join(".claude.json")));
    if let Some(state) = &state {
        add_servers(&mut config, MemoryScope::Central, &state["mcpServers"]);
        if let Some(cwd) = cwd {
            add_servers(
                &mut config,
                MemoryScope::Local,
                &state["projects"][cwd]["mcpServers"],
            );
        }
    }
    if let Some(cwd) = cwd.map(Path::new) {
        if let Some(shared) = read(&cwd.join(".mcp.json")) {
            add_servers(&mut config, MemoryScope::Local, &shared["mcpServers"]);
        }
        for name in [".claude/settings.json", ".claude/settings.local.json"] {
            if let Some(settings) = read(&cwd.join(name)) {
                add_settings(&mut config, MemoryScope::Local, &settings);
            }
        }
    }
    config
}

fn add_settings(config: &mut ClaudeConfig, scope: MemoryScope, settings: &Value) {
    for kind in ["allow", "ask", "deny"] {
        for rule in settings["permissions"][kind]
            .as_array()
            .into_iter()
            .flatten()
        {
            if let Some(rule) = rule.as_str() {
                config.permissions.push(PermissionRule {
                    scope,
                    kind: kind.into(),
                    rule: rule.into(),
                });
            }
        }
    }
    for (event, groups) in settings["hooks"].as_object().into_iter().flatten() {
        for group in groups.as_array().into_iter().flatten() {
            for hook in group["hooks"].as_array().into_iter().flatten() {
                if let Some(command) = hook["command"].as_str() {
                    config.hooks.push(Hook {
                        scope,
                        event: event.clone(),
                        matcher: group["matcher"].as_str().map(Into::into),
                        command: command.into(),
                    });
                }
            }
        }
    }
}

fn add_servers(config: &mut ClaudeConfig, scope: MemoryScope, servers: &Value) {
    for (name, server) in servers.as_object().into_iter().flatten() {
        let (transport, target) = match server["url"].as_str() {
            // Addresses can carry a key after the question mark, so that part is dropped.
            Some(url) => (
                server["type"].as_str().unwrap_or("http"),
                url.split(['?', '#']).next().unwrap_or_default().to_string(),
            ),
            None => {
                let mut line = vec![server["command"].as_str().unwrap_or_default()];
                line.extend(
                    server["args"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str),
                );
                ("stdio", line.join(" "))
            }
        };
        config.mcp.push(McpServer {
            scope,
            name: name.clone(),
            transport: transport.into(),
            target,
        });
    }
}

#[cfg(test)]
mod tests {
    use harbor_domain::{SessionDetails, SessionId};

    use super::*;

    #[test]
    fn reads_servers_hooks_and_rules_without_secrets() {
        let base = std::env::temp_dir().join(format!("harbor-config-{}", std::process::id()));
        let claude = base.join(".claude");
        let project = base.join("app");
        fs::create_dir_all(&claude).unwrap();
        fs::create_dir_all(project.join(".claude")).unwrap();
        fs::write(
            claude.join("settings.json"),
            r#"{"permissions":{"allow":["Bash(git status)"],"deny":["Read(.env)"]},
                "hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"echo hi"}]}]}}"#,
        )
        .unwrap();
        fs::write(
            base.join(".claude.json"),
            r#"{"mcpServers":{"jira":{"type":"stdio","command":"npx","args":["-y","jira-mcp"],"env":{"TOKEN":"s3cret"}}}}"#,
        )
        .unwrap();
        fs::write(
            project.join(".mcp.json"),
            r#"{"mcpServers":{"docs":{"type":"http","url":"https://x.test/mcp?key=s3cret","headers":{"A":"s3cret"}}}}"#,
        )
        .unwrap();
        fs::write(
            project.join(".claude/settings.json"),
            r#"{"permissions":{"ask":["Bash(rm:*)"]},
                "hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"./check.sh"}]}]}}"#,
        )
        .unwrap();

        let session = Session {
            id: SessionId("s".into()),
            project: "p".into(),
            updated_unix: None,
            pinned: false,
            archived: false,
            renamed: false,
            folder_id: None,
            details: SessionDetails {
                cwd: Some(project.to_string_lossy().into_owned()),
                ..SessionDetails::default()
            },
        };
        let config = read_config(&claude, Some(&session));
        let central_only = read_config(&claude, None);
        fs::remove_dir_all(&base).unwrap();

        assert!(!format!("{config:?}").contains("s3cret"));
        let servers: Vec<_> = config
            .mcp
            .iter()
            .map(|s| (s.name.as_str(), s.transport.as_str(), s.target.as_str()))
            .collect();
        assert_eq!(
            servers,
            [
                ("jira", "stdio", "npx -y jira-mcp"),
                ("docs", "http", "https://x.test/mcp")
            ]
        );
        let hooks: Vec<_> = config
            .hooks
            .iter()
            .map(|h| (h.event.as_str(), h.matcher.as_deref(), h.command.as_str()))
            .collect();
        assert_eq!(
            hooks,
            [
                ("SessionStart", None, "echo hi"),
                ("PreToolUse", Some("Bash"), "./check.sh")
            ]
        );
        let rules: Vec<_> = config
            .permissions
            .iter()
            .map(|r| (r.kind.as_str(), r.rule.as_str()))
            .collect();
        assert_eq!(
            rules,
            [
                ("allow", "Bash(git status)"),
                ("deny", "Read(.env)"),
                ("ask", "Bash(rm:*)")
            ]
        );
        assert_eq!((central_only.mcp.len(), central_only.hooks.len()), (1, 1));
    }
}
