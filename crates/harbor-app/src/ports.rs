use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use harbor_domain::{
    Activity, FileDiff, GitStatus, MemoryFile, Session, SessionId, SessionMark, Turn,
};

use crate::AppError;

pub trait SessionStore: Send + Sync {
    fn list(&self) -> Result<Vec<Session>, AppError>;
    fn transcript(&self, project: &str, id: &SessionId) -> Result<Vec<Turn>, AppError>;
    fn activity(&self, project: &str, id: &SessionId) -> Result<Activity, AppError>;
    /// Memory files for every project, plus those of `session`'s project when one is given.
    fn memory(&self, session: Option<&Session>) -> Result<Vec<MemoryFile>, AppError>;
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct FileVersions {
    pub before: Option<Vec<u8>>,
    pub after: Option<Vec<u8>>,
}

pub trait Marks: Send + Sync {
    /// Only sessions that have at least one mark appear.
    fn all(&self) -> Result<HashMap<SessionId, SessionMark>, AppError>;
    fn set_pinned(&self, id: &SessionId, pinned: bool) -> Result<(), AppError>;
    fn set_archived(&self, id: &SessionId, archived: bool) -> Result<(), AppError>;
    /// `None` goes back to the title Claude Code recorded.
    fn set_title(&self, id: &SessionId, title: Option<&str>) -> Result<(), AppError>;
}

pub trait Git: Send + Sync {
    /// `None` when the folder is not inside a git repository.
    fn status(&self, folder: &Path) -> Result<Option<GitStatus>, AppError>;
    /// Changes to one file since the last commit. `file` is relative to `folder`.
    fn diff(&self, folder: &Path, file: &str) -> Result<FileDiff, AppError>;
    /// The file as it is on disk now and as it was in the last commit. Either can be missing.
    fn versions(&self, folder: &Path, file: &str) -> Result<FileVersions, AppError>;
    /// Creates a worktree beside the repository on a new branch and returns its folder.
    fn add_worktree(&self, repository: &Path, branch: &str) -> Result<PathBuf, AppError>;
}
