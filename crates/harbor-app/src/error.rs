#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("could not read sessions: {0}")]
    Store(String),
    #[error("git failed: {0}")]
    Git(String),
    #[error("session not found")]
    NotFound,
    #[error("not a valid session reference")]
    InvalidReference,
}
