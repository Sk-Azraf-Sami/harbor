use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Mutex,
};

use harbor_app::{ports::Marks, AppError};
use harbor_domain::{SessionId, SessionMark};
use rusqlite::Connection;

/// Applied in order; `PRAGMA user_version` records how many have run. Never edit one that has shipped.
const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/0001_pins.sql"),
    include_str!("../migrations/0002_archive_titles.sql"),
];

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

    /// `table` is always one of this file's own table names, never text from outside.
    fn set_flag(&self, table: &str, id: &SessionId, on: bool) -> Result<(), AppError> {
        let sql = if on {
            format!("INSERT OR IGNORE INTO {table} (session_id) VALUES (?1)")
        } else {
            format!("DELETE FROM {table} WHERE session_id = ?1")
        };
        self.conn()
            .execute(&sql, [&id.0])
            .map(drop)
            .map_err(store_error)
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl Marks for SqliteStore {
    fn all(&self) -> Result<HashMap<SessionId, SessionMark>, AppError> {
        let conn = self.conn();
        let mut marks: HashMap<SessionId, SessionMark> = HashMap::new();
        let mut read = |sql: &str, apply: &dyn Fn(&mut SessionMark, Option<String>)| {
            let mut query = conn.prepare(sql)?;
            let mut rows = query.query([])?;
            while let Some(row) = rows.next()? {
                let mark = marks.entry(SessionId(row.get(0)?)).or_default();
                apply(mark, row.get(1)?);
            }
            Ok::<_, rusqlite::Error>(())
        };
        read("SELECT session_id, NULL FROM pins", &|m, _| m.pinned = true).map_err(store_error)?;
        read("SELECT session_id, NULL FROM archived", &|m, _| {
            m.archived = true;
        })
        .map_err(store_error)?;
        read("SELECT session_id, title FROM titles", &|m, title| {
            m.title = title;
        })
        .map_err(store_error)?;
        Ok(marks)
    }

    fn set_pinned(&self, id: &SessionId, pinned: bool) -> Result<(), AppError> {
        self.set_flag("pins", id, pinned)
    }

    fn set_archived(&self, id: &SessionId, archived: bool) -> Result<(), AppError> {
        self.set_flag("archived", id, archived)
    }

    fn set_title(&self, id: &SessionId, title: Option<&str>) -> Result<(), AppError> {
        let conn = self.conn();
        let done = match title {
            Some(title) => conn.execute(
                "INSERT INTO titles (session_id, title) VALUES (?1, ?2)
                 ON CONFLICT (session_id) DO UPDATE SET title = excluded.title",
                [&id.0, title],
            ),
            None => conn.execute("DELETE FROM titles WHERE session_id = ?1", [&id.0]),
        };
        done.map(drop).map_err(store_error)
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
        let marks = store.all().unwrap();
        assert_eq!(marks.len(), 1);
        assert!(marks[&id("a")].pinned);
    }

    #[test]
    fn archive_and_title_are_kept_per_session() {
        let store = SqliteStore::in_memory().unwrap();
        store.set_archived(&id("a"), true).unwrap();
        store.set_title(&id("a"), Some("first")).unwrap();
        store.set_title(&id("a"), Some("second")).unwrap();
        store.set_title(&id("b"), Some("gone")).unwrap();
        store.set_title(&id("b"), None).unwrap();
        let marks = store.all().unwrap();
        assert_eq!(
            marks[&id("a")],
            SessionMark {
                pinned: false,
                archived: true,
                title: Some("second".into())
            }
        );
        assert!(!marks.contains_key(&id("b")));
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
        let marks = SqliteStore::open(&path).unwrap().all().unwrap();
        std::fs::remove_dir_all(path.parent().unwrap().parent().unwrap()).unwrap();
        assert!(marks[&id("a")].pinned);
    }
}
