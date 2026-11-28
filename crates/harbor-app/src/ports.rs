use harbor_domain::Session;

use crate::AppError;

pub trait SessionStore: Send + Sync {
    fn list(&self) -> Result<Vec<Session>, AppError>;
}
