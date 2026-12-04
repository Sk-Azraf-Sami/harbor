use std::{cmp::Reverse, path::PathBuf};

use harbor_domain::{
    Activity, Attachment, ClaudeConfig, Folder, MemoryFile, PastedImage, SearchHit, Session,
    SessionId, Turn, UsageReport,
};

use crate::{
    export,
    ports::{Marks, SessionStore},
    usage_report, AppError, ExportFormat, Query,
};

const MATCHES_PER_SESSION: usize = 5;
const MAX_TITLE_CHARS: usize = 200;
/// A session file written this recently probably has Claude Code attached to it.
const IN_USE_SECS: u64 = 120;
const MAX_FOLDER_CHARS: usize = 60;

fn folder_name(name: &str) -> Result<&str, AppError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::InvalidName("a folder needs a name"));
    }
    if name.chars().count() > MAX_FOLDER_CHARS {
        return Err(AppError::InvalidName("that folder name is too long"));
    }
    Ok(name)
}

pub struct SessionService<S, M> {
    store: S,
    marks: M,
}

impl<S: SessionStore, M: Marks> SessionService<S, M> {
    pub fn new(store: S, marks: M) -> Self {
        Self { store, marks }
    }

    pub fn recent(&self) -> Result<Vec<Session>, AppError> {
        let mut marks = self.marks.all()?;
        let mut sessions = self.store.list()?;
        for session in &mut sessions {
            let Some(mark) = marks.remove(&session.id) else {
                continue;
            };
            session.pinned = mark.pinned;
            session.archived = mark.archived;
            session.folder_id = mark.folder;
            if let Some(title) = mark.title {
                session.details.title = Some(title);
                session.renamed = true;
            }
        }
        sessions.sort_by_key(|s| Reverse(s.updated_unix));
        Ok(sessions)
    }

    pub fn find(&self, project: &str, id: &SessionId) -> Result<Session, AppError> {
        let found = self
            .recent()?
            .into_iter()
            .find(|s| s.project == project && &s.id == id);
        found.ok_or(AppError::NotFound)
    }

    pub fn transcript(&self, project: &str, id: &SessionId) -> Result<Vec<Turn>, AppError> {
        self.store.transcript(project, id)
    }

    pub fn set_pinned(&self, id: &SessionId, pinned: bool) -> Result<(), AppError> {
        self.marks.set_pinned(id, pinned)
    }

    pub fn set_archived(&self, id: &SessionId, archived: bool) -> Result<(), AppError> {
        self.marks.set_archived(id, archived)
    }

    /// An empty title goes back to the one Claude Code recorded.
    pub fn rename(&self, id: &SessionId, title: &str) -> Result<(), AppError> {
        let title: String = title.trim().chars().take(MAX_TITLE_CHARS).collect();
        self.marks
            .set_title(id, Some(title.as_str()).filter(|t| !t.is_empty()))
    }

    pub fn move_to_folder(&self, id: &SessionId, folder: Option<u32>) -> Result<(), AppError> {
        self.marks.set_folder(id, folder)
    }

    pub fn folders(&self) -> Result<Vec<Folder>, AppError> {
        self.marks.folders()
    }

    pub fn create_folder(&self, name: &str) -> Result<Folder, AppError> {
        self.marks.create_folder(folder_name(name)?)
    }

    pub fn rename_folder(&self, id: u32, name: &str) -> Result<(), AppError> {
        self.marks.rename_folder(id, folder_name(name)?)
    }

    pub fn delete_folder(&self, id: u32) -> Result<(), AppError> {
        self.marks.delete_folder(id)
    }

    /// The files to remove when a session is deleted. Refused while the session looks to be in use.
    pub fn files_to_delete(
        &self,
        project: &str,
        id: &SessionId,
        now_unix: u64,
    ) -> Result<Vec<PathBuf>, AppError> {
        let session = self.find(project, id)?;
        let idle_for = now_unix.saturating_sub(session.updated_unix.unwrap_or(0));
        if idle_for < IN_USE_SECS {
            return Err(AppError::InUse);
        }
        self.store.files(project, id)
    }

    pub fn export(
        &self,
        format: ExportFormat,
        project: &str,
        id: &SessionId,
    ) -> Result<String, AppError> {
        let session = self.find(project, id)?;
        Ok(export(
            format,
            &session,
            &self.store.transcript(project, id)?,
        ))
    }

    /// Newest sessions first. A session whose file cannot be read is skipped, not treated as a failure.
    pub fn search(&self, text: &str, is_regex: bool) -> Result<Vec<SearchHit>, AppError> {
        let query = Query::new(text, is_regex)?;
        let mut hits = Vec::new();
        for session in self.recent()? {
            let Ok(turns) = self.store.transcript(&session.project, &session.id) else {
                continue;
            };
            let mut matches = query.matches(&turns);
            if matches.is_empty() {
                continue;
            }
            let total = matches.len() as u32;
            matches.truncate(MATCHES_PER_SESSION);
            hits.push(SearchHit {
                session_id: session.id,
                title: session.details.title,
                matches,
                total,
            });
        }
        Ok(hits)
    }

    pub fn usage(&self) -> Result<UsageReport, AppError> {
        Ok(usage_report(&self.recent()?))
    }

    pub fn activity(&self, project: &str, id: &SessionId) -> Result<Activity, AppError> {
        self.store.activity(project, id)
    }

    pub fn memory(&self, session: Option<(&str, &SessionId)>) -> Result<Vec<MemoryFile>, AppError> {
        let session = session
            .map(|(project, id)| self.find(project, id))
            .transpose()?;
        self.store.memory(session.as_ref())
    }

    pub fn config(&self, session: Option<(&str, &SessionId)>) -> Result<ClaudeConfig, AppError> {
        let session = session
            .map(|(project, id)| self.find(project, id))
            .transpose()?;
        self.store.config(session.as_ref())
    }

    pub fn attachments(&self, project: &str, id: &SessionId) -> Result<Vec<Attachment>, AppError> {
        self.store.attachments(project, id)
    }

    pub fn pasted_image(
        &self,
        project: &str,
        id: &SessionId,
        number: u32,
    ) -> Result<Option<PastedImage>, AppError> {
        self.store.pasted_image(project, id, number)
    }
}
