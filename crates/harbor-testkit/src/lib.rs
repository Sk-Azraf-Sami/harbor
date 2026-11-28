use std::{collections::HashMap, sync::Mutex};

use harbor_app::{
    ports::{Marks, SessionStore},
    AppError,
};
use harbor_domain::{
    Activity, MemoryFile, Role, Session, SessionDetails, SessionId, SessionMark, Turn,
};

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
    marks: Mutex<HashMap<SessionId, SessionMark>>,
}

impl FakeMarks {
    fn change(&self, id: &SessionId, edit: impl FnOnce(&mut SessionMark)) -> Result<(), AppError> {
        edit(self.marks.lock().unwrap().entry(id.clone()).or_default());
        Ok(())
    }
}

impl Marks for FakeMarks {
    fn all(&self) -> Result<HashMap<SessionId, SessionMark>, AppError> {
        Ok(self.marks.lock().unwrap().clone())
    }

    fn set_pinned(&self, id: &SessionId, pinned: bool) -> Result<(), AppError> {
        self.change(id, |m| m.pinned = pinned)
    }

    fn set_archived(&self, id: &SessionId, archived: bool) -> Result<(), AppError> {
        self.change(id, |m| m.archived = archived)
    }

    fn set_title(&self, id: &SessionId, title: Option<&str>) -> Result<(), AppError> {
        self.change(id, |m| m.title = title.map(Into::into))
    }
}

pub fn session(id: &str, updated_unix: u64) -> Session {
    Session {
        id: SessionId(id.into()),
        project: "project".into(),
        updated_unix: Some(updated_unix),
        pinned: false,
        archived: false,
        renamed: false,
        details: SessionDetails::default(),
    }
}
