use std::{
    collections::HashMap,
    fs,
    io::BufReader,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

use harbor_app::{ports::SessionStore, AppError};
use harbor_domain::{
    Activity, Attachment, ClaudeConfig, MemoryFile, PastedImage, Session, SessionDetails,
    SessionId, Turn,
};

use crate::{
    read_activity, read_attachments, read_config, read_image, read_memory, read_turns, summarise,
};

/// Reads `<root>/<project>/<session-id>.jsonl`, the layout Claude Code uses under `~/.claude/projects`.
pub struct FsSessionStore {
    root: PathBuf,
    cache: Mutex<HashMap<PathBuf, Parsed>>,
}

/// What was read from one session file, kept until the file changes. Nothing is written to disk.
#[derive(Default)]
struct Parsed {
    stamp: Option<(SystemTime, u64)>,
    details: Option<SessionDetails>,
    turns: Option<Arc<Vec<Turn>>>,
}

impl FsSessionStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            cache: Mutex::default(),
        }
    }

    /// Runs `read` on the cached entry for `path`, emptied first when the file's time or size has changed.
    fn cached<T>(&self, path: &Path, read: impl FnOnce(&mut Parsed) -> T) -> T {
        let stamp = fs::metadata(path)
            .ok()
            .and_then(|m| Some((m.modified().ok()?, m.len())));
        let mut cache = self.cache.lock().unwrap_or_else(|p| p.into_inner());
        let entry = cache.entry(path.to_path_buf()).or_default();
        // A file whose stamp cannot be read is never trusted from the cache.
        if stamp.is_none() || entry.stamp != stamp {
            *entry = Parsed {
                stamp,
                ..Parsed::default()
            };
        }
        read(entry)
    }
}

impl FsSessionStore {
    fn path(&self, project: &str, id: &SessionId) -> Result<PathBuf, AppError> {
        // Both parts come from the UI, so neither may point outside the projects folder.
        if !is_plain_name(project) || !is_plain_name(&id.0) {
            return Err(AppError::InvalidReference);
        }
        Ok(self.root.join(project).join(format!("{}.jsonl", id.0)))
    }

    fn open(&self, project: &str, id: &SessionId) -> Result<BufReader<fs::File>, AppError> {
        let path = self.path(project, id)?;
        if !is_real_file(&path) {
            return Err(AppError::NotFound);
        }
        fs::File::open(path)
            .map(BufReader::new)
            .map_err(|_| AppError::NotFound)
    }

    fn details(&self, path: &Path) -> SessionDetails {
        self.cached(path, |entry| {
            entry
                .details
                .get_or_insert_with(|| {
                    fs::File::open(path)
                        .map(|f| summarise(BufReader::new(f)))
                        .unwrap_or_default()
                })
                .clone()
        })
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
                // A link could point anywhere on disk; only real files inside the projects folder are sessions.
                let is_plain_file = file.file_type().is_ok_and(|kind| kind.is_file());
                if !is_plain_file || path.extension().and_then(|e| e.to_str()) != Some("jsonl") {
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
                let details = self.details(&path);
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
        let path = self.path(project, id)?;
        let turns = self.cached(&path, |entry| match &entry.turns {
            Some(turns) => Ok(Arc::clone(turns)),
            None => {
                if !is_real_file(&path) {
                    return Err(AppError::NotFound);
                }
                let file = fs::File::open(&path).map_err(|_| AppError::NotFound)?;
                let turns = Arc::new(read_turns(BufReader::new(file)));
                entry.turns = Some(Arc::clone(&turns));
                Ok(turns)
            }
        })?;
        Ok(turns.to_vec())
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

    fn attachments(&self, project: &str, id: &SessionId) -> Result<Vec<Attachment>, AppError> {
        let claude_dir = self.root.parent().ok_or(AppError::NotFound)?;
        Ok(read_attachments(self.open(project, id)?, claude_dir, &id.0))
    }

    fn pasted_image(
        &self,
        project: &str,
        id: &SessionId,
        number: u32,
    ) -> Result<Option<PastedImage>, AppError> {
        Ok(read_image(self.open(project, id)?, number))
    }

    fn files(&self, project: &str, id: &SessionId) -> Result<Vec<PathBuf>, AppError> {
        let file = self.path(project, id)?;
        if !is_real_file(&file) {
            return Err(AppError::NotFound);
        }
        // Claude Code keeps subagent transcripts and large tool results in a folder named after the session.
        let folder = file.with_extension("");
        let has_folder = fs::symlink_metadata(&folder).is_ok_and(|m| m.file_type().is_dir());
        Ok(std::iter::once(file)
            .chain(has_folder.then_some(folder))
            .collect())
    }

    fn activity(&self, project: &str, id: &SessionId) -> Result<Activity, AppError> {
        let cwd = self.details(&self.path(project, id)?).cwd;
        Ok(read_activity(self.open(project, id)?, cwd.as_deref()))
    }
}

/// True for a regular file that is not a symbolic link.
fn is_real_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_file())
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

    #[test]
    fn a_changed_file_is_read_again_and_an_unchanged_one_is_not() {
        let root = std::env::temp_dir().join(format!("harbor-cache-{}", std::process::id()));
        let project = root.join("p");
        fs::create_dir_all(&project).unwrap();
        let file = project.join("s.jsonl");
        let id = SessionId("s".into());
        fs::write(
            &file,
            "{\"type\":\"user\",\"message\":{\"content\":\"first\"}}\n",
        )
        .unwrap();

        let store = FsSessionStore::new(&root);
        assert_eq!(store.transcript("p", &id).unwrap()[0].text, "first");
        assert_eq!(store.list().unwrap()[0].details.messages, 1);
        assert_eq!(store.cache.lock().unwrap().len(), 1);

        // A different length is enough to tell the file changed, whatever the clock's resolution.
        fs::write(
            &file,
            "{\"type\":\"user\",\"message\":{\"content\":\"second prompt\"}}\n{\"type\":\"user\",\"message\":{\"content\":\"third\"}}\n",
        )
        .unwrap();
        let turns = store.transcript("p", &id).unwrap();
        let listed = store.list().unwrap();
        fs::remove_dir_all(&root).unwrap();

        assert_eq!(turns[0].text, "second prompt");
        assert_eq!(listed[0].details.messages, 2);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_a_file_elsewhere_is_not_a_session() {
        let root = std::env::temp_dir().join(format!("harbor-link-{}", std::process::id()));
        let project = root.join("p");
        fs::create_dir_all(&project).unwrap();
        let outside = root.join("outside.jsonl");
        fs::write(
            &outside,
            "{\"type\":\"user\",\"message\":{\"content\":\"private\"}}\n",
        )
        .unwrap();
        std::os::unix::fs::symlink(&outside, project.join("link.jsonl")).unwrap();

        let store = FsSessionStore::new(&root);
        let listed = store.list().unwrap();
        let read = store.transcript("p", &SessionId("link".into()));
        fs::remove_dir_all(&root).unwrap();

        assert!(listed.is_empty());
        assert!(matches!(read, Err(AppError::NotFound)));
    }
}
