use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::Mutex,
};

use harbor_app::{ports::Marks, AppError};
use harbor_domain::SessionId;
use rusqlite::Connection;

/// Applied in order; `PRAGMA user_version` records how many have run. Never edit one that has shipped.
const MIGRATIONS: &[&str] = &[include_str!("../migrations/0001_pins.sql")];

pub struct SqliteStore {
    conn: Mutex<Connection>,
}

fn store_error(e: impl std::fmt::Display) -> AppError {
    AppError::Store(e.to_string())
}

/// `$XDG_CONFIG_HOME/harbor/harbor.db`, falling back to `~/.config`.
pub fn default_path() -> PathBuf {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
        });
    config.join("harbor/harbor.db")
}

impl SqliteStore {
    pub fn open(path: &Path) -> Result<Self, AppError> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(store_error)?;
        }
        Self::prepare(Connection::open(path).map_err(store_error)?)
    }

    pub fn in_memory() -> Result<Self, AppError> {
        Self::prepare(Connection::open_in_memory().map_err(store_error)?)
    }

    fn prepare(conn: Connection) -> Result<Self, AppError> {
        let done: u32 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(store_error)?;
        for (number, sql) in (1u32..).zip(MIGRATIONS).skip(done as usize) {
            conn.execute_batch(sql).map_err(store_error)?;
            conn.pragma_update(None, "user_version", number)
                .map_err(store_error)?;
        }
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl Marks for SqliteStore {
    fn pinned(&self) -> Result<HashSet<SessionId>, AppError> {
        let conn = self.conn();
        let mut query = conn
            .prepare("SELECT session_id FROM pins")
            .map_err(store_error)?;
        let ids = query
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(store_error)?;
        ids.map(|id| id.map(SessionId).map_err(store_error))
            .collect()
    }

    fn set_pinned(&self, id: &SessionId, pinned: bool) -> Result<(), AppError> {
        let sql = if pinned {
            "INSERT OR IGNORE INTO pins (session_id) VALUES (?1)"
        } else {
            "DELETE FROM pins WHERE session_id = ?1"
        };
        self.conn()
            .execute(sql, [&id.0])
            .map(drop)
            .map_err(store_error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> SessionId {
        SessionId(text.into())
    }

    #[test]
    fn pins_can_be_set_and_cleared() {
        let store = SqliteStore::in_memory().unwrap();
        store.set_pinned(&id("a"), true).unwrap();
        store.set_pinned(&id("a"), true).unwrap();
        store.set_pinned(&id("b"), true).unwrap();
        store.set_pinned(&id("b"), false).unwrap();
        assert_eq!(store.pinned().unwrap(), HashSet::from([id("a")]));
    }

    #[test]
    fn pins_survive_reopening_and_migrations_run_once() {
        let path = std::env::temp_dir().join(format!(
            "harbor-store-{}/nested/harbor.db",
            std::process::id()
        ));
        SqliteStore::open(&path)
            .unwrap()
            .set_pinned(&id("a"), true)
            .unwrap();
        let pinned = SqliteStore::open(&path).unwrap().pinned().unwrap();
        std::fs::remove_dir_all(path.parent().unwrap().parent().unwrap()).unwrap();
        assert_eq!(pinned, HashSet::from([id("a")]));
    }
}
