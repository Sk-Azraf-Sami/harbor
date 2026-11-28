#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("could not read sessions: {0}")]
    Store(String),
    #[error("git failed: {0}")]
    Git(String),
    #[error("that is not a valid pattern: {0}")]
    InvalidPattern(String),
    #[error("session not found")]
    NotFound,
    #[error("more than one session matches")]
    Ambiguous,
    #[error("not a valid session reference")]
    InvalidReference,
}
