use std::cmp::Reverse;

use harbor_domain::{Session, SessionId, Turn};

use crate::{
    ports::{Marks, SessionStore},
    AppError,
};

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
}
