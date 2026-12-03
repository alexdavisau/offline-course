//! Invite and reset links for server accounts. An admin creates a user without a
//! password and hands them a link; the same kind of link resets a forgotten
//! password. The secret travels only in the link's fragment and in request
//! bodies; the table keeps its SHA-256 digest.

use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

use super::session::SessionStore;
use super::token::{digest, new_secret};
use super::{password, unix_seconds, AccountStore, Clock, User};

/// A link works for this long after it is issued.
pub const INVITE_TTL_SECS: i64 = 7 * 24 * 60 * 60;

/// What a link is for. Both set a password; an invite is the first one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvitePurpose {
    Invite,
    Reset,
}

impl InvitePurpose {
    pub fn as_str(self) -> &'static str {
        match self {
            InvitePurpose::Invite => "invite",
            InvitePurpose::Reset => "reset",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s {
            "invite" => Some(InvitePurpose::Invite),
            "reset" => Some(InvitePurpose::Reset),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub enum InviteError {
    /// Unknown, used, expired, revoked, or its user is gone or disabled.
    /// One answer for all of them.
    Gone,
    /// The new password fails the policy; the message is for the person.
    WeakPassword(String),
    /// `issue` for a user that does not exist.
    NoSuchUser,
    Db(anyhow::Error),
}

impl fmt::Display for InviteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InviteError::Gone => write!(f, "this link has expired or has already been used"),
            InviteError::WeakPassword(msg) => write!(f, "{msg}"),
            InviteError::NoSuchUser => write!(f, "no such user"),
            InviteError::Db(e) => write!(f, "invites database: {e}"),
        }
    }
}

impl std::error::Error for InviteError {}

impl From<rusqlite::Error> for InviteError {
    fn from(e: rusqlite::Error) -> Self {
        InviteError::Db(e.into())
    }
}

impl From<super::AccountError> for InviteError {
    fn from(e: super::AccountError) -> Self {
        InviteError::Db(e.into())
    }
}

/// A live link: whose it is and what it is for.
#[derive(Debug, Clone)]
pub struct Invite {
    pub user: User,
    pub purpose: InvitePurpose,
}

pub struct InviteStore {
    conn: Mutex<Connection>,
    accounts: Arc<AccountStore>,
    sessions: Arc<SessionStore>,
    clock: Arc<dyn Clock>,
}

impl InviteStore {
    /// Opens `progress.db` through `db::open` and creates the invites table.
    /// Open it after `SessionStore`: redeeming ends sessions in the same
    /// transaction that sets the password.
    pub fn open(
        path: &Path,
        accounts: Arc<AccountStore>,
        sessions: Arc<SessionStore>,
        clock: Arc<dyn Clock>,
    ) -> anyhow::Result<Self> {
        let mut conn = crate::db::open(path)?;
        crate::db::create_schema(
            &mut conn,
            "CREATE TABLE IF NOT EXISTS invites (
                 id_digest TEXT PRIMARY KEY,
                 user_id TEXT NOT NULL,
                 purpose TEXT NOT NULL CHECK (purpose IN ('invite', 'reset')),
                 created_by TEXT NOT NULL,
                 created_at INTEGER NOT NULL,
                 expires_at INTEGER NOT NULL,
                 used_at INTEGER
             );
             CREATE INDEX IF NOT EXISTS invites_user ON invites (user_id);",
        )?;
        Ok(InviteStore {
            conn: Mutex::new(conn),
            accounts,
            sessions,
            clock,
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn now(&self) -> i64 {
        unix_seconds(self.clock.now())
    }

    /// A new link secret for `user_id`, good for 7 days, issued by the admin
    /// `by`. Any unused link for the same user and purpose stops working.
    /// The secret is returned once and never stored.
    pub fn issue(
        &self,
        user_id: &str,
        purpose: InvitePurpose,
        by: &str,
    ) -> Result<String, InviteError> {
        if self.accounts.get(user_id)?.is_none() {
            return Err(InviteError::NoSuchUser);
        }
        let now = self.now();
        let secret = new_secret();
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute("DELETE FROM invites WHERE expires_at <= ?1", [now])?;
        tx.execute(
            "DELETE FROM invites WHERE user_id = ?1 AND purpose = ?2 AND used_at IS NULL",
            params![user_id, purpose.as_str()],
        )?;
        tx.execute(
            "INSERT INTO invites (id_digest, user_id, purpose, created_by, created_at, expires_at, used_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL)",
            params![
                digest(&secret),
                user_id,
                purpose.as_str(),
                by,
                now,
                now + INVITE_TTL_SECS
            ],
        )?;
        tx.commit()?;
        Ok(secret)
    }

    /// The live link `secret` names, or `Gone`.
    pub fn lookup(&self, secret: &str) -> Result<Invite, InviteError> {
        let row: Option<(String, String)> = self
            .conn()
            .query_row(
                "SELECT user_id, purpose FROM invites
                 WHERE id_digest = ?1 AND used_at IS NULL AND expires_at > ?2",
                params![digest(secret), self.now()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((user_id, purpose)) = row else {
            return Err(InviteError::Gone);
        };
        let purpose = InvitePurpose::parse(&purpose).ok_or(InviteError::Gone)?;
        match self.accounts.get(&user_id)? {
            Some(user) if !user.disabled => Ok(Invite { user, purpose }),
            _ => Err(InviteError::Gone),
        }
    }

    /// Uses the link once: checks the policy, sets the password, and in the
    /// same transaction marks the link used, ends the user's other links and
    /// deletes **all** of their sessions and revokes every paired device (a
    /// reset is the "I lost my laptop" path). Then starts a fresh session
    /// and returns the user with its secret (for the cookie). A refused password leaves the link usable.
    ///
    /// Hashes with Argon2id: call it off the async threads.
    pub fn redeem(&self, secret: &str, new_password: &str) -> Result<(User, String), InviteError> {
        let Invite { user, .. } = self.lookup(secret)?;
        password::check_policy(new_password, &user.username).map_err(InviteError::WeakPassword)?;
        let hash = password::hash(new_password);
        let now = self.now();
        {
            let mut conn = self.conn();
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            // Claims the link; a concurrent redeem of the same secret finds
            // it used and gets `Gone`.
            let claimed = tx.execute(
                "UPDATE invites SET used_at = ?2
                 WHERE id_digest = ?1 AND used_at IS NULL AND expires_at > ?2",
                params![digest(secret), now],
            )?;
            if claimed == 0 {
                return Err(InviteError::Gone);
            }
            let set = tx.execute(
                "UPDATE users SET password_hash = ?2 WHERE id = ?1 AND disabled = 0",
                params![user.id, hash],
            )?;
            if set == 0 {
                return Err(InviteError::Gone);
            }
            tx.execute(
                "DELETE FROM invites WHERE user_id = ?1 AND used_at IS NULL",
                [&user.id],
            )?;
            tx.execute("DELETE FROM sessions WHERE user_id = ?1", [&user.id])?;
            super::revoke_devices(&tx, &user.id)?;
            tx.commit()?;
        }
        let (session, _) = self.sessions.create(&user.id).map_err(InviteError::Db)?;
        Ok((user, session))
    }
}
