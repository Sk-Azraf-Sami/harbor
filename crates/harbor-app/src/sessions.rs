use std::cmp::Reverse;

use harbor_domain::Session;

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
}
