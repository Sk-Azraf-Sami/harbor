#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("could not read sessions: {0}")]
    Store(String),
    #[error("session not found")]
    NotFound,
    #[error("not a valid session reference")]
    InvalidReference,
}
