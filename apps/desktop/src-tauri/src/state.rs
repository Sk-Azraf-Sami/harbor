use std::path::PathBuf;

use harbor_app::SessionService;
use harbor_git::CliGit;
use harbor_pty::Terminals;
use harbor_store::SqliteStore;
use harbor_transcript::FsSessionStore;

pub struct AppState {
    pub sessions: SessionService<FsSessionStore, SqliteStore>,
    pub terminals: Terminals,
    pub git: CliGit,
}

impl AppState {
    pub fn new() -> Self {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
        // Losing pins for one run is better than refusing to start because the database cannot be opened.
        let marks = SqliteStore::open(&harbor_store::default_path())
            .or_else(|_| SqliteStore::in_memory())
            .expect("an in-memory database can always be opened");
        Self {
            sessions: SessionService::new(
                FsSessionStore::new(home.join(".claude/projects")),
                marks,
            ),
            terminals: Terminals::default(),
            git: CliGit,
        }
    }
}
