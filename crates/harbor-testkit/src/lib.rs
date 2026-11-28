use std::{collections::HashSet, sync::Mutex};

use harbor_app::{
    ports::{Marks, SessionStore},
    AppError,
};
use harbor_domain::{Activity, MemoryFile, Role, Session, SessionDetails, SessionId, Turn};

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

    fn transcript(&self, _project: &str, id: &SessionId) -> Result<Vec<Turn>, AppError> {
        Ok(vec![Turn {
            role: Role::User,
            text: format!("prompt in {}", id.0),
            tools: Vec::new(),
        }])
    }

    fn activity(&self, _project: &str, _id: &SessionId) -> Result<Activity, AppError> {
        Ok(Activity::default())
    }

    fn memory(&self, _session: Option<&Session>) -> Result<Vec<MemoryFile>, AppError> {
        Ok(Vec::new())
    }
}

#[derive(Default)]
pub struct FakeMarks {
    pinned: Mutex<HashSet<SessionId>>,
}

impl Marks for FakeMarks {
    fn pinned(&self) -> Result<HashSet<SessionId>, AppError> {
        Ok(self.pinned.lock().unwrap().clone())
    }

    fn set_pinned(&self, id: &SessionId, pinned: bool) -> Result<(), AppError> {
        let mut set = self.pinned.lock().unwrap();
        if pinned {
            set.insert(id.clone());
        } else {
            set.remove(id);
        }
        Ok(())
    }
}

pub fn session(id: &str, updated_unix: u64) -> Session {
    Session {
        id: SessionId(id.into()),
        project: "project".into(),
        updated_unix: Some(updated_unix),
        pinned: false,
        details: SessionDetails::default(),
    }
}
