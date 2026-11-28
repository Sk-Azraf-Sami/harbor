use std::path::PathBuf;

use harbor_app::SessionService;
use harbor_git::CliGit;
use harbor_pty::Terminals;
use harbor_store::SqliteStore;
use harbor_transcript::FsSessionStore;

#[derive(Clone, serde::Serialize)]
pub struct DataPaths {
    pub sessions: PathBuf,
    pub database: PathBuf,
    /// False when the database could not be opened and pins last only for this run.
    pub database_saved: bool,
    /// Executable files here can be run from the command palette.
    pub scripts: PathBuf,
}

pub struct AppState {
    pub sessions: SessionService<FsSessionStore, SqliteStore>,
    pub terminals: Terminals,
    pub git: CliGit,
    pub schedules: SqliteStore,
    pub paths: DataPaths,
}

impl AppState {
    pub fn new() -> Self {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
        // Losing pins for one run is better than refusing to start because the database cannot be opened.
        let sessions = home.join(".claude/projects");
        let database = harbor_store::default_path();
        let opened = SqliteStore::open(&database);
        let database_saved = opened.is_ok();
        let marks = opened
            .or_else(|_| SqliteStore::in_memory())
            .expect("an in-memory database can always be opened");
        Self {
            sessions: SessionService::new(FsSessionStore::new(sessions.clone()), marks),
            terminals: Terminals::default(),
            git: CliGit,
            // A second connection to the same file; the first one belongs to the session service.
            schedules: SqliteStore::open(&database)
                .or_else(|_| SqliteStore::in_memory())
                .expect("an in-memory database can always be opened"),
            paths: DataPaths {
                sessions,
                database,
                database_saved,
                scripts: harbor_store::default_path().with_file_name("scripts"),
            },
        }
    }
}
