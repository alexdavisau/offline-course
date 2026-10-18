//! Working files on the server (design §3.11): each user's lesson files and
//! answer drafts, kept as rows in `progress.db`. The server never writes
//! them to disk and never runs them.
//!
//! Every write takes the next number from the user's own counter
//! (`user_seq`), so `seq` orders a user's writes whatever the devices'
//! clocks say; it is the sync cursor (`since`).

use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde::Serialize;

use super::{unix_seconds, Clock};

/// The largest working file, in bytes.
pub const MAX_FILE_BYTES: usize = 256 * 1024;
/// The most one lesson revision may hold for a user, conflict copies included.
pub const MAX_LESSON_BYTES: usize = 2 * 1024 * 1024;
/// What a losing version is kept as: `<name>.conflict`.
pub const CONFLICT_SUFFIX: &str = ".conflict";

/// `<name>.conflict`.
pub fn conflict_name(name: &str) -> String {
    format!("{name}{CONFLICT_SUFFIX}")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorkFile {
    pub user_id: String,
    pub module_id: String,
    pub lesson_key: String,
    pub revision: i64,
    pub name: String,
    pub content: String,
    /// Unix seconds, from the device that made the edit.
    pub edited_at: i64,
    pub device_id: String,
    pub seq: i64,
}

/// What a write did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum PutOutcome {
    /// Written as the file, under this new `seq`.
    Stored { seq: i64 },
    /// Both sides changed since `base_seq`. The later edit holds the name
    /// (at `winner_seq`); the other is kept as `loser_name`.
    Conflict { winner_seq: i64, loser_name: String },
    /// The stored content was already this; nothing was written.
    Unchanged,
}

#[derive(Debug)]
pub enum FileError {
    /// Over [`MAX_FILE_BYTES`] or [`MAX_LESSON_BYTES`]; the message is for the person.
    TooLarge(String),
    Db(rusqlite::Error),
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileError::TooLarge(msg) => write!(f, "{msg}"),
            FileError::Db(e) => write!(f, "working files database: {e}"),
        }
    }
}

impl std::error::Error for FileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FileError::Db(e) => Some(e),
            FileError::TooLarge(_) => None,
        }
    }
}

impl From<rusqlite::Error> for FileError {
    fn from(e: rusqlite::Error) -> Self {
        FileError::Db(e)
    }
}

/// Which lesson revision a file belongs to.
struct Place<'a> {
    user: &'a str,
    module: &'a str,
    key: &'a str,
    revision: i64,
}

pub struct FileStore {
    conn: Mutex<Connection>,
    clock: Arc<dyn Clock>,
    /// The server's own device id, for edits made in its web pages.
    device_id: String,
}

const COLUMNS: &str =
    "user_id, module_id, lesson_key, revision, name, content, edited_at, device_id, seq";

fn row(r: &rusqlite::Row) -> rusqlite::Result<WorkFile> {
    Ok(WorkFile {
        user_id: r.get(0)?,
        module_id: r.get(1)?,
        lesson_key: r.get(2)?,
        revision: r.get(3)?,
        name: r.get(4)?,
        content: r.get(5)?,
        edited_at: r.get(6)?,
        device_id: r.get(7)?,
        seq: r.get(8)?,
    })
}

impl FileStore {
    /// Opens `progress.db` through `db::open` and creates the tables.
    /// `device_id` and `clock` stamp the edits made through the server's
    /// own pages ([`overwrite`](Self::overwrite)).
    pub fn open(path: &Path, clock: Arc<dyn Clock>, device_id: &str) -> anyhow::Result<Self> {
        let mut conn = crate::db::open(path)?;
        crate::db::create_schema(
            &mut conn,
            "CREATE TABLE IF NOT EXISTS user_seq (
                 user_id TEXT PRIMARY KEY,
                 seq INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS work_files (
                 user_id TEXT NOT NULL,
                 module_id TEXT NOT NULL,
                 lesson_key TEXT NOT NULL,
                 revision INTEGER NOT NULL,
                 name TEXT NOT NULL,
                 content TEXT NOT NULL,
                 edited_at INTEGER NOT NULL,
                 device_id TEXT NOT NULL,
                 seq INTEGER NOT NULL,
                 PRIMARY KEY (user_id, module_id, lesson_key, revision, name)
             );
             CREATE INDEX IF NOT EXISTS work_files_seq ON work_files (user_id, seq);",
        )?;
        Ok(FileStore {
            conn: Mutex::new(conn),
            clock,
            device_id: device_id.to_string(),
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn get(
        &self,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
        name: &str,
    ) -> Result<Option<WorkFile>, FileError> {
        let place = Place {
            user,
            module,
            key,
            revision,
        };
        Ok(fetch(&self.conn(), &place, name)?)
    }

    /// Every file of one lesson revision, by name.
    pub fn list(
        &self,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
    ) -> Result<Vec<WorkFile>, FileError> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT {COLUMNS} FROM work_files
             WHERE user_id = ?1 AND module_id = ?2 AND lesson_key = ?3 AND revision = ?4
             ORDER BY name"
        ))?;
        let rows = stmt
            .query_map(params![user, module, key, revision], row)?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// Writes `content` as `name` from a device that last saw `base_seq`
    /// (§3.11). With no row, or `base_seq` equal to the row's `seq`, it is
    /// stored. The same content is `Unchanged`. Otherwise both sides
    /// changed: the later `edited_at` holds the name (a tie goes to the
    /// higher `device_id`) and the other is kept as `<name>.conflict`,
    /// replacing any earlier conflict copy.
    #[allow(clippy::too_many_arguments)]
    pub fn put(
        &self,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
        name: &str,
        content: &str,
        edited_at: i64,
        device_id: &str,
        base_seq: Option<i64>,
    ) -> Result<PutOutcome, FileError> {
        let place = Place {
            user,
            module,
            key,
            revision,
        };
        let incoming = Edit {
            content,
            edited_at,
            device_id,
        };
        self.write(&place, name, incoming, Base::Seen(base_seq))
    }

    /// An edit made in the server's own pages, where the browser holds the
    /// only copy: it replaces the stored file whatever its `seq`, stamped
    /// with the server's device id and the time now.
    pub fn overwrite(
        &self,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
        name: &str,
        content: &str,
    ) -> Result<PutOutcome, FileError> {
        let place = Place {
            user,
            module,
            key,
            revision,
        };
        let incoming = Edit {
            content,
            edited_at: unix_seconds(self.clock.now()),
            device_id: &self.device_id,
        };
        self.write(&place, name, incoming, Base::Any)
    }

    fn write(
        &self,
        place: &Place,
        name: &str,
        incoming: Edit,
        base: Base,
    ) -> Result<PutOutcome, FileError> {
        check_file_size(name, incoming.content)?;
        let mut conn = self.conn();
        // IMMEDIATE: the read, the size check and the write see one state.
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let stored = fetch(&tx, place, name)?;
        let stored = match stored {
            Some(s) if s.content == incoming.content => return Ok(PutOutcome::Unchanged),
            Some(s) => s,
            None => {
                check_lesson_size(&tx, place, &[(name, incoming.content)])?;
                let seq = upsert(&tx, place, name, &incoming)?;
                tx.commit()?;
                return Ok(PutOutcome::Stored { seq });
            }
        };
        let current = match base {
            Base::Any => true,
            Base::Seen(seen) => seen == Some(stored.seq),
        };
        if current {
            check_lesson_size(&tx, place, &[(name, incoming.content)])?;
            let seq = upsert(&tx, place, name, &incoming)?;
            tx.commit()?;
            return Ok(PutOutcome::Stored { seq });
        }
        let loser_name = conflict_name(name);
        let incoming_wins = (incoming.edited_at, incoming.device_id)
            >= (stored.edited_at, stored.device_id.as_str());
        let outcome = if incoming_wins {
            let loser = Edit {
                content: &stored.content,
                edited_at: stored.edited_at,
                device_id: &stored.device_id,
            };
            check_lesson_size(
                &tx,
                place,
                &[(name, incoming.content), (&loser_name, loser.content)],
            )?;
            let winner_seq = upsert(&tx, place, name, &incoming)?;
            upsert(&tx, place, &loser_name, &loser)?;
            PutOutcome::Conflict {
                winner_seq,
                loser_name,
            }
        } else {
            check_lesson_size(&tx, place, &[(&loser_name, incoming.content)])?;
            upsert(&tx, place, &loser_name, &incoming)?;
            PutOutcome::Conflict {
                winner_seq: stored.seq,
                loser_name,
            }
        };
        tx.commit()?;
        Ok(outcome)
    }

    /// Removes one file; `false` when there was none.
    pub fn delete(
        &self,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
        name: &str,
    ) -> Result<bool, FileError> {
        let n = self.conn().execute(
            "DELETE FROM work_files
             WHERE user_id = ?1 AND module_id = ?2 AND lesson_key = ?3 AND revision = ?4 AND name = ?5",
            params![user, module, key, revision, name],
        )?;
        Ok(n > 0)
    }

    /// The user's files written after `seq`, oldest first.
    pub fn since(&self, user: &str, seq: i64) -> Result<Vec<WorkFile>, FileError> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT {COLUMNS} FROM work_files WHERE user_id = ?1 AND seq > ?2 ORDER BY seq"
        ))?;
        let rows = stmt
            .query_map(params![user, seq], row)?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }
}

/// One version of a file's text and who made it when.
struct Edit<'a> {
    content: &'a str,
    edited_at: i64,
    device_id: &'a str,
}

enum Base {
    /// The writer last saw this `seq` (`None`: it never saw the file).
    Seen(Option<i64>),
    /// The writer holds the only copy: replace whatever is stored.
    Any,
}

fn fetch(conn: &Connection, p: &Place, name: &str) -> rusqlite::Result<Option<WorkFile>> {
    conn.query_row(
        &format!(
            "SELECT {COLUMNS} FROM work_files
             WHERE user_id = ?1 AND module_id = ?2 AND lesson_key = ?3 AND revision = ?4 AND name = ?5"
        ),
        params![p.user, p.module, p.key, p.revision, name],
        row,
    )
    .optional()
}

/// Takes the user's next `seq` and writes the row under it.
fn upsert(tx: &Transaction, p: &Place, name: &str, e: &Edit) -> rusqlite::Result<i64> {
    let seq: i64 = tx.query_row(
        "INSERT INTO user_seq (user_id, seq) VALUES (?1, 1)
         ON CONFLICT (user_id) DO UPDATE SET seq = seq + 1
         RETURNING seq",
        [p.user],
        |r| r.get(0),
    )?;
    tx.execute(
        "INSERT INTO work_files (user_id, module_id, lesson_key, revision, name, content, edited_at, device_id, seq)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT (user_id, module_id, lesson_key, revision, name) DO UPDATE SET
             content = excluded.content, edited_at = excluded.edited_at,
             device_id = excluded.device_id, seq = excluded.seq",
        params![p.user, p.module, p.key, p.revision, name, e.content, e.edited_at, e.device_id, seq],
    )?;
    Ok(seq)
}

fn check_file_size(name: &str, content: &str) -> Result<(), FileError> {
    if content.len() > MAX_FILE_BYTES {
        return Err(FileError::TooLarge(format!(
            "{name} is over {} KB, the most a working file can hold",
            MAX_FILE_BYTES / 1024
        )));
    }
    Ok(())
}

/// Refuses writes that would take the lesson revision over
/// [`MAX_LESSON_BYTES`]. `writes` replace the rows of the same name.
fn check_lesson_size(
    tx: &Transaction,
    p: &Place,
    writes: &[(&str, &str)],
) -> Result<(), FileError> {
    let mut stmt = tx.prepare(
        "SELECT name, length(CAST(content AS BLOB)) FROM work_files
         WHERE user_id = ?1 AND module_id = ?2 AND lesson_key = ?3 AND revision = ?4",
    )?;
    let rows: Vec<(String, i64)> = stmt
        .query_map(params![p.user, p.module, p.key, p.revision], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?
        .collect::<Result<_, _>>()?;
    let kept: i64 = rows
        .into_iter()
        .filter(|(name, _)| !writes.iter().any(|(w, _)| w == name))
        .map(|(_, n)| n)
        .sum();
    let added: usize = writes.iter().map(|(_, c)| c.len()).sum();
    if kept as usize + added > MAX_LESSON_BYTES {
        return Err(FileError::TooLarge(format!(
            "this lesson's files would be over {} MB together",
            MAX_LESSON_BYTES / (1024 * 1024)
        )));
    }
    Ok(())
}
