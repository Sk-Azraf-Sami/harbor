use std::path::PathBuf;

use harbor_app::SessionService;
use harbor_transcript::FsSessionStore;

pub struct AppState {
    pub sessions: SessionService<FsSessionStore>,
}

impl AppState {
    pub fn new() -> Self {
        let projects =
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".claude/projects");
        Self {
            sessions: SessionService::new(FsSessionStore::new(projects)),
        }
    }
}
