use std::{fs, io::BufReader, path::PathBuf, time::UNIX_EPOCH};

use harbor_app::{ports::SessionStore, AppError};
use harbor_domain::{Activity, ClaudeConfig, MemoryFile, Session, SessionId, Turn};

use crate::{read_activity, read_config, read_memory, read_turns, summarise};

/// Reads `<root>/<project>/<session-id>.jsonl`, the layout Claude Code uses under `~/.claude/projects`.
pub struct FsSessionStore {
    root: PathBuf,
}

impl FsSessionStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

impl FsSessionStore {
    fn open(&self, project: &str, id: &SessionId) -> Result<BufReader<fs::File>, AppError> {
        // Both parts come from the UI, so neither may point outside the projects folder.
        if !is_plain_name(project) || !is_plain_name(&id.0) {
            return Err(AppError::InvalidReference);
        }
        let path = self.root.join(project).join(format!("{}.jsonl", id.0));
        fs::File::open(path)
            .map(BufReader::new)
            .map_err(|_| AppError::NotFound)
    }
}

impl SessionStore for FsSessionStore {
    fn list(&self) -> Result<Vec<Session>, AppError> {
        let mut sessions = Vec::new();
        let Ok(projects) = fs::read_dir(&self.root) else {
            return Ok(sessions);
        };
        for project in projects.flatten().filter(|p| p.path().is_dir()) {
            let name = project.file_name().to_string_lossy().into_owned();
            let files = fs::read_dir(project.path()).map_err(|e| AppError::Store(e.to_string()))?;
            for file in files.flatten() {
                let path = file.path();
                if path.extension().and_then(|e| e.to_str()) != Some("jsonl") {
                    continue;
                }
                let Some(id) = path.file_stem().and_then(|s| s.to_str()) else {
                    continue;
                };
                let updated_unix = file
                    .metadata()
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs());
                let details = fs::File::open(&path)
                    .map(|f| summarise(BufReader::new(f)))
                    .unwrap_or_default();
                sessions.push(Session {
                    id: SessionId(id.into()),
                    project: name.clone(),
                    updated_unix,
                    pinned: false,
                    archived: false,
                    renamed: false,
                    folder_id: None,
                    details,
                });
            }
        }
        Ok(sessions)
    }

    fn transcript(&self, project: &str, id: &SessionId) -> Result<Vec<Turn>, AppError> {
        Ok(read_turns(self.open(project, id)?))
    }

    fn memory(&self, session: Option<&Session>) -> Result<Vec<MemoryFile>, AppError> {
        // The projects folder sits inside the Claude folder that holds the central files.
        let claude_dir = self.root.parent().ok_or(AppError::NotFound)?;
        Ok(read_memory(claude_dir, session))
    }

    fn config(&self, session: Option<&Session>) -> Result<ClaudeConfig, AppError> {
        let claude_dir = self.root.parent().ok_or(AppError::NotFound)?;
        Ok(read_config(claude_dir, session))
    }

    fn activity(&self, project: &str, id: &SessionId) -> Result<Activity, AppError> {
        let cwd = summarise(self.open(project, id)?).cwd;
        Ok(read_activity(self.open(project, id)?, cwd.as_deref()))
    }
}

fn is_plain_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', '\0'])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_root_is_an_empty_list() {
        let store = FsSessionStore::new("/nonexistent/harbor-test");
        assert!(store.list().unwrap().is_empty());
    }

    #[test]
    fn transcript_rejects_paths_that_leave_the_root() {
        let store = FsSessionStore::new("/tmp");
        for (project, id) in [("..", "x"), ("a/b", "x"), ("a", "../x"), ("", "x")] {
            let got = store.transcript(project, &SessionId(id.into()));
            assert!(
                matches!(got, Err(AppError::InvalidReference)),
                "{project} {id}"
            );
        }
        assert!(matches!(
            store.transcript("a", &SessionId("missing".into())),
            Err(AppError::NotFound)
        ));
    }

    #[test]
    fn lists_only_jsonl_files() {
        let root = std::env::temp_dir().join(format!("harbor-transcript-{}", std::process::id()));
        let project = root.join("-home-me-app");
        fs::create_dir_all(&project).unwrap();
        fs::write(
            project.join("abc.jsonl"),
            "{\"type\":\"ai-title\",\"aiTitle\":\"Hello\"}\n",
        )
        .unwrap();
        fs::write(project.join("notes.txt"), "").unwrap();

        let sessions = FsSessionStore::new(&root).list().unwrap();
        fs::remove_dir_all(&root).unwrap();

        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].id.0, "abc");
        assert_eq!(sessions[0].project, "-home-me-app");
        assert_eq!(sessions[0].details.title.as_deref(), Some("Hello"));
    }
}
