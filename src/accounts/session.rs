//! Login sessions on the server. The browser holds a random secret in the
//! `trainer_session` cookie; the table keeps only its SHA-256 digest.
//!
//! Two kinds share the table. A browser session lives 30 days after it was
//! last used. A phone app's session (the installed web app) is linked to
//! an app device (`device_id`) and never expires through use: it ends when
//! the person signs out, the device is revoked, or the account is
//! disabled or its password reset (which delete every session of the
//! user). Its cookie is sent again by `/api/me` once the one sent at
//! sign-in has under 200 days left ([`SessionStore::app_cookie_due`]).

use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

use super::token::{digest, new_secret};
use super::{unix_seconds, AccountStore, Clock, User};

/// A session lives this long after it was last used.
pub const SESSION_TTL_SECS: i64 = 30 * 24 * 60 * 60;
/// Sliding the expiry writes to the database at most this often per session.
const SLIDE_EVERY_SECS: i64 = 60 * 60;
/// An app session's `expires_at`: never reached, and never slid.
pub const APP_SESSION_EXPIRES_AT: i64 = i64::MAX;
/// The app session cookie's `Max-Age`: 400 days, the browsers' cap.
pub const APP_COOKIE_MAX_AGE_SECS: i64 = 34_560_000;
/// The app cookie is sent again once it has less than this left.
pub const APP_COOKIE_RENEW_UNDER_SECS: i64 = 200 * 24 * 60 * 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub user_id: String,
    /// Unix seconds.
    pub created_at: i64,
    /// Unix seconds; [`APP_SESSION_EXPIRES_AT`] for an app session.
    pub expires_at: i64,
    /// The app device this session signs in, if it is one.
    pub device_id: Option<String>,
}

pub struct SessionStore {
    conn: Mutex<Connection>,
    accounts: Arc<AccountStore>,
    clock: Arc<dyn Clock>,
}

impl SessionStore {
    /// Opens `progress.db` through `db::open` and creates the sessions
    /// table, adding `device_id` to one made before the phone app.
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
        migrate_device_id(&mut conn)?;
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
            device_id: None,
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
            device_id: None,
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

    /// The phone app's sign-in: like [`Self::create_if_password`], but
    /// also records an app device named `device_name` and links the
    /// session to it, a session that never expires. The password check,
    /// the device and the session are one IMMEDIATE transaction, so a
    /// reset or a disable either lands first (and this is `None`) or
    /// after (and deletes the session and revokes the device).
    pub fn create_app_if_password(
        &self,
        user_id: &str,
        password_hash: &str,
        device_name: &str,
    ) -> anyhow::Result<Option<(String, Session)>> {
        let now = self.now();
        let secret = new_secret();
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute("DELETE FROM sessions WHERE expires_at <= ?1", [now])?;
        let still = tx
            .prepare("SELECT 1 FROM users WHERE id = ?1 AND password_hash = ?2 AND disabled = 0")?
            .exists(params![user_id, password_hash])?;
        if !still {
            return Ok(None);
        }
        let device = super::devices::insert_app_device(&tx, user_id, device_name, now)?;
        tx.execute(
            "INSERT INTO sessions (id_digest, user_id, created_at, last_seen, expires_at, device_id)
             VALUES (?1, ?2, ?3, ?3, ?4, ?5)",
            params![
                digest(&secret),
                user_id,
                now,
                APP_SESSION_EXPIRES_AT,
                device.id
            ],
        )?;
        tx.commit()?;
        Ok(Some((
            secret,
            Session {
                user_id: user_id.to_string(),
                created_at: now,
                expires_at: APP_SESSION_EXPIRES_AT,
                device_id: Some(device.id),
            },
        )))
    }

    /// The signed-in user, when `secret` names a live session of an
    /// enabled user. A browser session's use slides its expiry to 30 days
    /// from now, written at most once an hour; an app session's never
    /// moves (one a rollback to 0.15.0 left with a finite expiry is made
    /// lasting again on its next use). An expired session, an app session whose device is revoked
    /// or gone, or one whose user is gone or disabled, is deleted.
    pub fn resolve(&self, secret: &str) -> anyhow::Result<Option<User>> {
        let id = digest(secret);
        let now = self.now();
        let row: Option<(String, i64, i64, Option<String>)> = self
            .conn()
            .query_row(
                "SELECT user_id, last_seen, expires_at, device_id FROM sessions
                 WHERE id_digest = ?1",
                [&id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?;
        let Some((user_id, last_seen, expires_at, device_id)) = row else {
            return Ok(None);
        };
        let device_live = match &device_id {
            None => true,
            Some(device) => self
                .conn()
                .prepare("SELECT 1 FROM devices WHERE id = ?1 AND user_id = ?2 AND revoked = 0")?
                .exists(params![device, user_id])?,
        };
        if expires_at <= now || !device_live {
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
        // An app session that lived through a rollback to 0.15.0 had its
        // expiry slid like a browser session's: lasting again.
        if device_id.is_some() && expires_at != APP_SESSION_EXPIRES_AT {
            self.conn().execute(
                "UPDATE sessions SET expires_at = ?2 WHERE id_digest = ?1",
                params![id, APP_SESSION_EXPIRES_AT],
            )?;
        }
        if device_id.is_none() && now - last_seen >= SLIDE_EVERY_SECS {
            self.conn().execute(
                "UPDATE sessions SET last_seen = ?2, expires_at = ?3 WHERE id_digest = ?1",
                params![id, now, now + SESSION_TTL_SECS],
            )?;
        }
        // An app session's use is its device's last use, written at most
        // once an hour (backlog T6/T7), so a phone no longer used can be
        // told apart in the device list.
        if let (Some(device), true) = (&device_id, now - last_seen >= SLIDE_EVERY_SECS) {
            let mut conn = self.conn();
            let tx = conn.transaction()?;
            tx.execute(
                "UPDATE sessions SET last_seen = ?2 WHERE id_digest = ?1",
                params![id, now],
            )?;
            tx.execute(
                "UPDATE devices SET last_seen = MAX(last_seen, ?2) WHERE id = ?1",
                params![device, now],
            )?;
            tx.commit()?;
        }
        Ok(Some(user))
    }

    /// The app device the session `secret` is linked to, if any (the
    /// device list marks it as the one asking).
    pub fn device_of(&self, secret: &str) -> anyhow::Result<Option<String>> {
        Ok(self
            .conn()
            .query_row(
                "SELECT device_id FROM sessions WHERE id_digest = ?1",
                [digest(secret)],
                |r| r.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten())
    }

    /// Whether the app session `secret` names should have its cookie sent
    /// again: the cookie sent at sign-in has less than
    /// [`APP_COOKIE_RENEW_UNDER_SECS`] of its [`APP_COOKIE_MAX_AGE_SECS`]
    /// left. Read-only, so it stays `true` from then on and every
    /// `/api/me` sends the same 400-day cookie: a re-send lost with its
    /// response is made good by the next one, and the server never has to
    /// know which one the phone kept. Always `false` for a browser session
    /// (its cookie is never re-sent) or an unknown secret.
    pub fn app_cookie_due(&self, secret: &str) -> anyhow::Result<bool> {
        let signed_in_before = self.now() - (APP_COOKIE_MAX_AGE_SECS - APP_COOKIE_RENEW_UNDER_SECS);
        Ok(self
            .conn()
            .prepare(
                "SELECT 1 FROM sessions
                 WHERE id_digest = ?1 AND device_id IS NOT NULL AND created_at < ?2",
            )?
            .exists(params![digest(secret), signed_in_before])?)
    }

    /// Ends one session (sign out). Signing out an app session also
    /// revokes its device, so the person's device list doesn't keep it. An
    /// unknown secret is not an error.
    pub fn delete(&self, secret: &str) -> anyhow::Result<()> {
        let id = digest(secret);
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let device: Option<Option<String>> = tx
            .query_row(
                "SELECT device_id FROM sessions WHERE id_digest = ?1",
                [&id],
                |r| r.get(0),
            )
            .optional()?;
        tx.execute("DELETE FROM sessions WHERE id_digest = ?1", [&id])?;
        if let Some(Some(device)) = device {
            tx.execute("UPDATE devices SET revoked = 1 WHERE id = ?1", [&device])?;
            tx.execute("DELETE FROM sessions WHERE device_id = ?1", [&device])?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Ends every session of `user_id` (disabled, password reset).
    pub fn delete_all_for(&self, user_id: &str) -> anyhow::Result<()> {
        self.conn()
            .execute("DELETE FROM sessions WHERE user_id = ?1", [user_id])?;
        Ok(())
    }
}

/// Adds `sessions.device_id` to a table made before the phone app: every
/// row there is a browser session. One IMMEDIATE transaction, so two
/// processes opening the file can't both migrate.
fn migrate_device_id(conn: &mut Connection) -> anyhow::Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let has = tx
        .prepare("SELECT 1 FROM pragma_table_info('sessions') WHERE name = 'device_id'")?
        .exists([])?;
    if !has {
        tx.execute("ALTER TABLE sessions ADD COLUMN device_id TEXT", [])?;
    }
    tx.execute(
        "CREATE INDEX IF NOT EXISTS sessions_device ON sessions (device_id)",
        [],
    )?;
    tx.commit()?;
    Ok(())
}
