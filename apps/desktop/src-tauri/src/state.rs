use std::path::PathBuf;

use harbor_app::SessionService;
use harbor_pty::Terminals;
use harbor_transcript::FsSessionStore;

pub struct AppState {
    pub sessions: SessionService<FsSessionStore>,
    pub terminals: Terminals,
}

impl AppState {
    pub fn new() -> Self {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
        Self {
            sessions: SessionService::new(FsSessionStore::new(home.join(".claude/projects"))),
            terminals: Terminals::default(),
        }
    }
}
