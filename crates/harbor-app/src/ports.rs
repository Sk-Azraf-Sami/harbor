use harbor_domain::{Session, SessionId, Turn};

use crate::AppError;

pub trait SessionStore: Send + Sync {
    fn list(&self) -> Result<Vec<Session>, AppError>;
    fn transcript(&self, project: &str, id: &SessionId) -> Result<Vec<Turn>, AppError>;
}
