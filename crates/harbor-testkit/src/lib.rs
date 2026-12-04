use std::{collections::HashMap, sync::Mutex};

use harbor_app::{
    ports::{Marks, SessionStore},
    AppError,
};
use harbor_domain::{
    Activity, Attachment, ClaudeConfig, Folder, MemoryFile, PastedImage, Role, Session,
    SessionDetails, SessionId, SessionMark, Turn,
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

    fn config(&self, _session: Option<&Session>) -> Result<ClaudeConfig, AppError> {
        Ok(ClaudeConfig::default())
    }

    fn attachments(&self, _project: &str, _id: &SessionId) -> Result<Vec<Attachment>, AppError> {
        Ok(Vec::new())
    }

    fn pasted_image(
        &self,
        _project: &str,
        _id: &SessionId,
        _number: u32,
    ) -> Result<Option<PastedImage>, AppError> {
        Ok(None)
    }

    fn files(&self, project: &str, id: &SessionId) -> Result<Vec<std::path::PathBuf>, AppError> {
        Ok(vec![format!("/{project}/{}.jsonl", id.0).into()])
    }
}

#[derive(Default)]
pub struct FakeMarks {
    marks: Mutex<HashMap<SessionId, SessionMark>>,
    folders: Mutex<Vec<Folder>>,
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

    fn set_folder(&self, id: &SessionId, folder: Option<u32>) -> Result<(), AppError> {
        self.change(id, |m| m.folder = folder)
    }

    fn folders(&self) -> Result<Vec<Folder>, AppError> {
        Ok(self.folders.lock().unwrap().clone())
    }

    fn create_folder(&self, name: &str) -> Result<Folder, AppError> {
        let mut folders = self.folders.lock().unwrap();
        let folder = Folder {
            id: folders.iter().map(|f| f.id).max().unwrap_or(0) + 1,
            name: name.into(),
        };
        folders.push(folder.clone());
        Ok(folder)
    }

    fn rename_folder(&self, id: u32, name: &str) -> Result<(), AppError> {
        for folder in self.folders.lock().unwrap().iter_mut() {
            if folder.id == id {
                folder.name = name.into();
            }
        }
        Ok(())
    }

    fn delete_folder(&self, id: u32) -> Result<(), AppError> {
        self.folders.lock().unwrap().retain(|f| f.id != id);
        for mark in self.marks.lock().unwrap().values_mut() {
            if mark.folder == Some(id) {
                mark.folder = None;
            }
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
        archived: false,
        renamed: false,
        folder_id: None,
        details: SessionDetails::default(),
    }
}
