use std::cmp::Reverse;

use harbor_domain::{Activity, MemoryFile, SearchHit, Session, SessionId, Turn, UsageReport};

use crate::{
    ports::{Marks, SessionStore},
    usage_report, AppError, Query,
};

const MATCHES_PER_SESSION: usize = 5;

pub struct SessionService<S, M> {
    store: S,
    marks: M,
}

impl<S: SessionStore, M: Marks> SessionService<S, M> {
    pub fn new(store: S, marks: M) -> Self {
        Self { store, marks }
    }

    pub fn recent(&self) -> Result<Vec<Session>, AppError> {
        let pinned = self.marks.pinned()?;
        let mut sessions = self.store.list()?;
        for session in &mut sessions {
            session.pinned = pinned.contains(&session.id);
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
}
