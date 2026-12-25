use std::path::Path;

use chrono::{DateTime, DurationRound, NaiveDate, TimeDelta, Utc};
use rusqlite::{Connection, OptionalExtension, Row, params};
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::model::{NewTask, Priority, Source, Space, Task, TaskFilter};

// Applied in order and tracked with `PRAGMA user_version`: never edit a released
// migration, append a new one.
const MIGRATIONS: &[&str] = &["CREATE TABLE tasks (
        id              TEXT PRIMARY KEY,
        title           TEXT NOT NULL,
        description     TEXT NOT NULL DEFAULT '',
        space           TEXT NOT NULL,
        priority        INTEGER NOT NULL,
        due             TEXT,
        done            INTEGER NOT NULL DEFAULT 0,
        source_provider TEXT,
        source_id       TEXT,
        created_at      TEXT NOT NULL,
        updated_at      TEXT NOT NULL,
        -- Tombstone kept so sync can propagate deletions to other devices.
        deleted_at      TEXT
    );
    CREATE UNIQUE INDEX tasks_source ON tasks (source_provider, source_id)
        WHERE source_provider IS NOT NULL;"];

const TASK_COLUMNS: &str = "id, title, description, space, priority, due, done,
                            source_provider, source_id, created_at, updated_at";

// Clock precision differs between platforms; truncating keeps timestamps
// comparable across devices during sync.
fn now() -> DateTime<Utc> {
    Utc::now()
        .duration_trunc(TimeDelta::milliseconds(1))
        .expect("truncating to milliseconds cannot overflow")
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", true)?;
        let mut db = Database { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&mut self) -> Result<()> {
        let version: i64 = self
            .conn
            .pragma_query_value(None, "user_version", |row| row.get(0))?;
        let applied = usize::try_from(version)
            .map_err(|_| Error::InvalidData(format!("schema version {version}")))?;

        let tx = self.conn.transaction()?;
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(applied) {
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", i as i64 + 1)?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn create_task(&self, new: NewTask) -> Result<Task> {
        let now = now();
        let task = Task {
            id: Uuid::now_v7(),
            title: new.title,
            description: new.description,
            space: new.space,
            priority: new.priority,
            due: new.due,
            done: false,
            source: new.source,
            created_at: now,
            updated_at: now,
        };

        let (provider, external_id) = source_columns(&task.source);
        self.conn.execute(
            "INSERT INTO tasks (id, title, description, space, priority, due, done,
                                source_provider, source_id, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                task.id.to_string(),
                task.title,
                task.description,
                task.space.code(),
                task.priority.code(),
                task.due,
                task.done,
                provider,
                external_id,
                task.created_at,
                task.updated_at,
            ],
        )?;
        Ok(task)
    }

    pub fn get_task(&self, id: Uuid) -> Result<Option<Task>> {
        self.conn
            .query_row(
                &format!("SELECT {TASK_COLUMNS} FROM tasks WHERE id = ?1 AND deleted_at IS NULL"),
                params![id.to_string()],
                RawTask::from_row,
            )
            .optional()?
            .map(RawTask::into_task)
            .transpose()
    }

    pub fn list_tasks(&self, filter: &TaskFilter) -> Result<Vec<Task>> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {TASK_COLUMNS} FROM tasks
             WHERE deleted_at IS NULL
               AND (?1 IS NULL OR space = ?1)
               AND (?2 OR done = 0)
             ORDER BY done, due IS NULL, due, priority DESC, created_at"
        ))?;

        let rows = stmt.query_map(
            params![filter.space.map(Space::code), filter.include_done],
            RawTask::from_row,
        )?;
        rows.map(|row| row?.into_task()).collect()
    }

    pub fn update_task(&self, task: &mut Task) -> Result<()> {
        task.updated_at = now();
        let (provider, external_id) = source_columns(&task.source);
        let changed = self.conn.execute(
            "UPDATE tasks SET title = ?2, description = ?3, space = ?4, priority = ?5,
                    due = ?6, done = ?7, source_provider = ?8, source_id = ?9, updated_at = ?10
             WHERE id = ?1 AND deleted_at IS NULL",
            params![
                task.id.to_string(),
                task.title,
                task.description,
                task.space.code(),
                task.priority.code(),
                task.due,
                task.done,
                provider,
                external_id,
                task.updated_at,
            ],
        )?;
        ensure_found(changed, task.id)
    }

    pub fn toggle_task(&self, id: Uuid) -> Result<Task> {
        let mut task = self
            .get_task(id)?
            .ok_or_else(|| Error::NotFound(format!("task {id}")))?;
        task.done = !task.done;
        self.update_task(&mut task)?;
        Ok(task)
    }

    pub fn delete_task(&self, id: Uuid) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE tasks SET deleted_at = ?2, updated_at = ?2
             WHERE id = ?1 AND deleted_at IS NULL",
            params![id.to_string(), now()],
        )?;
        ensure_found(changed, id)
    }
}

// Row mappers must return `rusqlite::Error`, so decoding into domain types
// (which can fail with our own `Error`) happens in a second step.
struct RawTask {
    id: String,
    title: String,
    description: String,
    space: String,
    priority: i64,
    due: Option<NaiveDate>,
    done: bool,
    source_provider: Option<String>,
    source_id: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl RawTask {
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(RawTask {
            id: row.get(0)?,
            title: row.get(1)?,
            description: row.get(2)?,
            space: row.get(3)?,
            priority: row.get(4)?,
            due: row.get(5)?,
            done: row.get(6)?,
            source_provider: row.get(7)?,
            source_id: row.get(8)?,
            created_at: row.get(9)?,
            updated_at: row.get(10)?,
        })
    }

    fn into_task(self) -> Result<Task> {
        let source = match (self.source_provider, self.source_id) {
            (Some(provider), Some(external_id)) => Source::External {
                provider,
                external_id,
            },
            _ => Source::Local,
        };
        Ok(Task {
            id: Uuid::parse_str(&self.id)
                .map_err(|e| Error::InvalidData(format!("uuid {}: {e}", self.id)))?,
            title: self.title,
            description: self.description,
            space: Space::try_from(self.space.as_str())?,
            priority: Priority::try_from(self.priority)?,
            due: self.due,
            done: self.done,
            source,
            created_at: self.created_at,
            updated_at: self.updated_at,
        })
    }
}

fn source_columns(source: &Source) -> (Option<&str>, Option<&str>) {
    match source {
        Source::Local => (None, None),
        Source::External {
            provider,
            external_id,
        } => (Some(provider), Some(external_id)),
    }
}

fn ensure_found(rows_changed: usize, id: Uuid) -> Result<()> {
    if rows_changed == 0 {
        Err(Error::NotFound(format!("task {id}")))
    } else {
        Ok(())
    }
}
