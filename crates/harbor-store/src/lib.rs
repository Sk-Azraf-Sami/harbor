use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Mutex,
};

use harbor_app::{
    ports::{Marks, Schedules},
    AppError,
};
use harbor_domain::{Folder, Repeat, Schedule, SessionId, SessionMark};
use rusqlite::Connection;

/// Applied in order; `PRAGMA user_version` records how many have run. Never edit one that has shipped.
const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/0001_pins.sql"),
    include_str!("../migrations/0002_archive_titles.sql"),
    include_str!("../migrations/0003_folders.sql"),
    include_str!("../migrations/0004_schedules.sql"),
];

type Apply = dyn Fn(&mut SessionMark, &rusqlite::Row) -> rusqlite::Result<()>;

pub struct SqliteStore {
    conn: Mutex<Connection>,
}

fn store_error(e: impl std::fmt::Display) -> AppError {
    AppError::Store(e.to_string())
}

/// A broken rule here is the user's doing (a name already taken, a folder just deleted), so it gets plain words.
fn folder_error(e: rusqlite::Error) -> AppError {
    match e.sqlite_error_code() {
        Some(rusqlite::ErrorCode::ConstraintViolation) => {
            AppError::InvalidName("that folder name is taken, or the folder no longer exists")
        }
        _ => store_error(e),
    }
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
        // SQLite ignores foreign keys unless asked on every connection; deleting a folder relies on them.
        conn.pragma_update(None, "foreign_keys", true)
            .map_err(store_error)?;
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
        let mut read = |sql: &str, apply: &Apply| {
            let mut query = conn.prepare(sql)?;
            let mut rows = query.query([])?;
            while let Some(row) = rows.next()? {
                let mark = marks.entry(SessionId(row.get(0)?)).or_default();
                apply(mark, row)?;
            }
            Ok::<_, rusqlite::Error>(())
        };
        let steps: [(&str, &Apply); 4] = [
            ("SELECT session_id FROM pins", &|m, _| {
                m.pinned = true;
                Ok(())
            }),
            ("SELECT session_id FROM archived", &|m, _| {
                m.archived = true;
                Ok(())
            }),
            ("SELECT session_id, title FROM titles", &|m, row| {
                m.title = row.get(1)?;
                Ok(())
            }),
            (
                "SELECT session_id, folder_id FROM session_folders",
                &|m, row| {
                    m.folder = row.get(1)?;
                    Ok(())
                },
            ),
        ];
        for (sql, apply) in steps {
            read(sql, apply).map_err(store_error)?;
        }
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

    fn set_folder(&self, id: &SessionId, folder: Option<u32>) -> Result<(), AppError> {
        let conn = self.conn();
        let done = match folder {
            Some(folder) => conn.execute(
                "INSERT INTO session_folders (session_id, folder_id) VALUES (?1, ?2)
                 ON CONFLICT (session_id) DO UPDATE SET folder_id = excluded.folder_id",
                rusqlite::params![id.0, folder],
            ),
            None => conn.execute("DELETE FROM session_folders WHERE session_id = ?1", [&id.0]),
        };
        done.map(drop).map_err(folder_error)
    }

    fn folders(&self) -> Result<Vec<Folder>, AppError> {
        let conn = self.conn();
        let mut query = conn
            .prepare("SELECT id, name FROM folders ORDER BY name")
            .map_err(store_error)?;
        let rows = query
            .query_map([], |row| {
                Ok(Folder {
                    id: row.get(0)?,
                    name: row.get(1)?,
                })
            })
            .map_err(store_error)?;
        rows.map(|row| row.map_err(store_error)).collect()
    }

    fn create_folder(&self, name: &str) -> Result<Folder, AppError> {
        let conn = self.conn();
        conn.execute("INSERT INTO folders (name) VALUES (?1)", [name])
            .map_err(folder_error)?;
        let id = u32::try_from(conn.last_insert_rowid()).map_err(store_error)?;
        Ok(Folder {
            id,
            name: name.into(),
        })
    }

    fn rename_folder(&self, id: u32, name: &str) -> Result<(), AppError> {
        self.conn()
            .execute(
                "UPDATE folders SET name = ?2 WHERE id = ?1",
                rusqlite::params![id, name],
            )
            .map(drop)
            .map_err(folder_error)
    }

    fn delete_folder(&self, id: u32) -> Result<(), AppError> {
        self.conn()
            .execute("DELETE FROM folders WHERE id = ?1", [id])
            .map(drop)
            .map_err(store_error)
    }
}

impl Schedules for SqliteStore {
    fn list(&self) -> Result<Vec<Schedule>, AppError> {
        let conn = self.conn();
        let mut query = conn
            .prepare(
                "SELECT id, name, cwd, prompt, model, next_unix, daily, enabled, last_run_unix
                 FROM schedules ORDER BY next_unix",
            )
            .map_err(store_error)?;
        let rows = query
            .query_map([], |row| {
                Ok(Schedule {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    cwd: row.get(2)?,
                    prompt: row.get(3)?,
                    model: row.get(4)?,
                    next_unix: row.get::<_, i64>(5)?.max(0) as u64,
                    repeat: if row.get(6)? {
                        Repeat::Daily
                    } else {
                        Repeat::Once
                    },
                    enabled: row.get(7)?,
                    last_run_unix: row.get::<_, Option<i64>>(8)?.map(|t| t.max(0) as u64),
                })
            })
            .map_err(store_error)?;
        rows.map(|row| row.map_err(store_error)).collect()
    }

    fn save(&self, schedule: &Schedule) -> Result<Schedule, AppError> {
        let conn = self.conn();
        // SQLite picks a fresh id when given NULL, which is how a new schedule (id zero) is stored.
        let id = (schedule.id != 0).then_some(schedule.id);
        conn.execute(
            "INSERT INTO schedules (id, name, cwd, prompt, model, next_unix, daily, enabled, last_run_unix)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT (id) DO UPDATE SET name = excluded.name, cwd = excluded.cwd, prompt = excluded.prompt,
                 model = excluded.model, next_unix = excluded.next_unix, daily = excluded.daily,
                 enabled = excluded.enabled, last_run_unix = excluded.last_run_unix",
            rusqlite::params![
                id,
                schedule.name,
                schedule.cwd,
                schedule.prompt,
                schedule.model,
                schedule.next_unix as i64,
                schedule.repeat == Repeat::Daily,
                schedule.enabled,
                schedule.last_run_unix.map(|t| t as i64),
            ],
        )
        .map_err(store_error)?;
        let id = match id {
            Some(id) => id,
            None => u32::try_from(conn.last_insert_rowid()).map_err(store_error)?,
        };
        Ok(Schedule {
            id,
            ..schedule.clone()
        })
    }

    fn delete(&self, id: u32) -> Result<(), AppError> {
        self.conn()
            .execute("DELETE FROM schedules WHERE id = ?1", [id])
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
                title: Some("second".into()),
                folder: None,
            }
        );
        assert!(!marks.contains_key(&id("b")));
    }

    #[test]
    fn deleting_a_folder_keeps_its_sessions_but_empties_them() {
        let store = SqliteStore::in_memory().unwrap();
        let work = store.create_folder("Work").unwrap();
        let home = store.create_folder("home").unwrap();
        assert!(store.create_folder("WORK").is_err());
        store.rename_folder(home.id, "Alpha").unwrap();
        let names: Vec<_> = store
            .folders()
            .unwrap()
            .into_iter()
            .map(|f| f.name)
            .collect();
        assert_eq!(names, ["Alpha", "Work"]);

        store.set_folder(&id("a"), Some(home.id)).unwrap();
        store.set_folder(&id("a"), Some(work.id)).unwrap();
        store.set_pinned(&id("a"), true).unwrap();
        assert_eq!(store.all().unwrap()[&id("a")].folder, Some(work.id));
        assert!(store.set_folder(&id("b"), Some(999)).is_err());

        store.delete_folder(work.id).unwrap();
        let mark = &store.all().unwrap()[&id("a")];
        assert_eq!((mark.folder, mark.pinned), (None, true));
    }

    #[test]
    fn schedules_are_added_changed_and_removed() {
        let store = SqliteStore::in_memory().unwrap();
        let new = Schedule {
            id: 0,
            name: "Morning".into(),
            cwd: "/work".into(),
            prompt: "review".into(),
            model: Some("opus".into()),
            next_unix: 2_000,
            repeat: Repeat::Daily,
            enabled: true,
            last_run_unix: None,
        };
        let saved = Schedules::save(&store, &new).unwrap();
        assert_ne!(saved.id, 0);
        let earlier = Schedules::save(
            &store,
            &Schedule {
                name: "Earlier".into(),
                next_unix: 1_000,
                repeat: Repeat::Once,
                ..new.clone()
            },
        )
        .unwrap();
        let changed = Schedule {
            enabled: false,
            last_run_unix: Some(2_005),
            ..saved.clone()
        };
        Schedules::save(&store, &changed).unwrap();
        assert_eq!(Schedules::list(&store).unwrap(), [earlier.clone(), changed]);

        Schedules::delete(&store, earlier.id).unwrap();
        assert_eq!(Schedules::list(&store).unwrap().len(), 1);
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
