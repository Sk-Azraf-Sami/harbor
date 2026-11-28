use harbor_app::{ports::SessionStore, AppError};
use harbor_domain::{Session, SessionDetails, SessionId, Turn};

pub struct FakeSessionStore {
    sessions: Vec<Session>,
}

impl FakeSessionStore {
    pub fn new(sessions: Vec<Session>) -> Self {
        Self { sessions }
    }
}

impl SessionStore for FakeSessionStore {
    fn list(&self) -> Result<Vec<Session>, AppError> {
        Ok(self.sessions.clone())
    }

    fn transcript(&self, _project: &str, _id: &SessionId) -> Result<Vec<Turn>, AppError> {
        Ok(Vec::new())
    }
}

pub fn session(id: &str, updated_unix: u64) -> Session {
    Session {
        id: SessionId(id.into()),
        project: "project".into(),
        updated_unix: Some(updated_unix),
        details: SessionDetails::default(),
    }
}
