use std::cmp::Reverse;

use harbor_domain::{Session, SessionId, Turn};

use crate::{ports::SessionStore, AppError};

pub struct SessionService<S> {
    store: S,
}

impl<S: SessionStore> SessionService<S> {
    pub fn new(store: S) -> Self {
        Self { store }
    }

    pub fn recent(&self) -> Result<Vec<Session>, AppError> {
        let mut sessions = self.store.list()?;
        sessions.sort_by_key(|s| Reverse(s.updated_unix));
        Ok(sessions)
    }

    pub fn transcript(&self, project: &str, id: &SessionId) -> Result<Vec<Turn>, AppError> {
        self.store.transcript(project, id)
    }

    pub fn find(&self, project: &str, id: &SessionId) -> Result<Session, AppError> {
        let found = self
            .store
            .list()?
            .into_iter()
            .find(|s| s.project == project && &s.id == id);
        found.ok_or(AppError::NotFound)
    }
}
