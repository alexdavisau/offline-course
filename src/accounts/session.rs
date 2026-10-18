//! Login sessions (design §3.11). The browser holds a random secret in the
//! `trainer_session` cookie; the table keeps only its SHA-256 digest.

use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OptionalExtension};

use super::token::{digest, new_secret};
use super::{unix_seconds, AccountStore, Clock, User};

/// A session lives this long after it was last used.
pub const SESSION_TTL_SECS: i64 = 30 * 24 * 60 * 60;
/// Sliding the expiry writes to the database at most this often per session.
const SLIDE_EVERY_SECS: i64 = 60 * 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub user_id: String,
    /// Unix seconds.
    pub created_at: i64,
    /// Unix seconds.
    pub expires_at: i64,
}

pub struct SessionStore {
    conn: Mutex<Connection>,
    accounts: Arc<AccountStore>,
    clock: Arc<dyn Clock>,
}

impl SessionStore {
    /// Opens `progress.db` through `db::open` and creates the sessions table.
    pub fn open(
        path: &Path,
        accounts: Arc<AccountStore>,
        clock: Arc<dyn Clock>,
    ) -> anyhow::Result<Self> {
        let mut conn = crate::db::open(path)?;
        crate::db::create_schema(
            &mut conn,
            "CREATE TABLE IF NOT EXISTS sessions (
                 id_digest TEXT PRIMARY KEY,
                 user_id TEXT NOT NULL,
                 created_at INTEGER NOT NULL,
                 last_seen INTEGER NOT NULL,
                 expires_at INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS sessions_user ON sessions (user_id);",
        )?;
        Ok(SessionStore {
            conn: Mutex::new(conn),
            accounts,
            clock,
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn now(&self) -> i64 {
        unix_seconds(self.clock.now())
    }

    /// Starts a session for `user_id`. The secret goes to the browser once
    /// and is never stored. Expired sessions are cleared out on the way.
    pub fn create(&self, user_id: &str) -> anyhow::Result<(String, Session)> {
        let now = self.now();
        let secret = new_secret();
        let session = Session {
            user_id: user_id.to_string(),
            created_at: now,
            expires_at: now + SESSION_TTL_SECS,
        };
        let conn = self.conn();
        conn.execute("DELETE FROM sessions WHERE expires_at <= ?1", [now])?;
        conn.execute(
            "INSERT INTO sessions (id_digest, user_id, created_at, last_seen, expires_at)
             VALUES (?1, ?2, ?3, ?3, ?4)",
            params![digest(&secret), user_id, now, session.expires_at],
        )?;
        Ok((secret, session))
    }

    /// Starts a session for `user_id` only while `password_hash` is still
    /// their password and they are enabled, checked in the same statement
    /// that inserts it. A sign-in whose password check overlapped a reset
    /// gets `None` instead of a session that outlives the reset (the reset
    /// commits its new hash and its session wipe together).
    pub fn create_if_password(
        &self,
        user_id: &str,
        password_hash: &str,
    ) -> anyhow::Result<Option<(String, Session)>> {
        let now = self.now();
        let secret = new_secret();
        let session = Session {
            user_id: user_id.to_string(),
            created_at: now,
            expires_at: now + SESSION_TTL_SECS,
        };
        let conn = self.conn();
        conn.execute("DELETE FROM sessions WHERE expires_at <= ?1", [now])?;
        let n = conn.execute(
            "INSERT INTO sessions (id_digest, user_id, created_at, last_seen, expires_at)
             SELECT ?1, ?2, ?3, ?3, ?4 FROM users
             WHERE id = ?2 AND password_hash = ?5 AND disabled = 0",
            params![
                digest(&secret),
                user_id,
                now,
                session.expires_at,
                password_hash
            ],
        )?;
        Ok((n == 1).then_some((secret, session)))
    }

    /// The signed-in user, when `secret` names a live session of an
    /// enabled user. Use slides the expiry to 30 days from now, written at
    /// most once an hour. An expired session, or one whose user is gone
    /// or disabled, is deleted.
    pub fn resolve(&self, secret: &str) -> anyhow::Result<Option<User>> {
        let id = digest(secret);
        let now = self.now();
        let row: Option<(String, i64, i64)> = self
            .conn()
            .query_row(
                "SELECT user_id, last_seen, expires_at FROM sessions WHERE id_digest = ?1",
                [&id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let Some((user_id, last_seen, expires_at)) = row else {
            return Ok(None);
        };
        if expires_at <= now {
            self.conn()
                .execute("DELETE FROM sessions WHERE id_digest = ?1", [&id])?;
            return Ok(None);
        }
        let user = match self.accounts.get(&user_id)? {
            Some(u) if !u.disabled => u,
            _ => {
                self.delete_all_for(&user_id)?;
                return Ok(None);
            }
        };
        if now - last_seen >= SLIDE_EVERY_SECS {
            self.conn().execute(
                "UPDATE sessions SET last_seen = ?2, expires_at = ?3 WHERE id_digest = ?1",
                params![id, now, now + SESSION_TTL_SECS],
            )?;
        }
        Ok(Some(user))
    }

    /// Ends one session (sign out). An unknown secret is not an error.
    pub fn delete(&self, secret: &str) -> anyhow::Result<()> {
        self.conn().execute(
            "DELETE FROM sessions WHERE id_digest = ?1",
            [digest(secret)],
        )?;
        Ok(())
    }

    /// Ends every session of `user_id` (disabled, password reset).
    pub fn delete_all_for(&self, user_id: &str) -> anyhow::Result<()> {
        self.conn()
            .execute("DELETE FROM sessions WHERE user_id = ?1", [user_id])?;
        Ok(())
    }
}
