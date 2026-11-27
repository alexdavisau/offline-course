//! Server accounts (design §3.11): users, their roles and password hashes,
//! kept in `progress.db` beside the event log.

pub mod devices;
pub mod files;
pub mod invite;
pub mod password;
pub mod prefs;
pub mod ratelimit;
pub mod session;
pub mod token;

use std::fmt;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UserRole {
    Learner,
    Admin,
    Facilitator,
}

impl UserRole {
    pub fn as_str(self) -> &'static str {
        match self {
            UserRole::Learner => "learner",
            UserRole::Admin => "admin",
            UserRole::Facilitator => "facilitator",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "learner" => Some(UserRole::Learner),
            "admin" => Some(UserRole::Admin),
            "facilitator" => Some(UserRole::Facilitator),
            _ => None,
        }
    }

    /// Roles are additive: learner 0 < facilitator 1 < admin 2. Never use
    /// the derived `Ord` (it sorts learner, admin, facilitator).
    pub fn rank(self) -> u8 {
        match self {
            UserRole::Learner => 0,
            UserRole::Facilitator => 1,
            UserRole::Admin => 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct User {
    pub id: String,
    pub username: String,
    pub display_name: String,
    /// Sorted (learner, admin, facilitator), without duplicates.
    pub roles: Vec<UserRole>,
    pub team_id: Option<String>,
    /// Unix seconds.
    pub created_at: i64,
    pub disabled: bool,
}

impl User {
    pub fn has_role(&self, role: UserRole) -> bool {
        self.roles.contains(&role)
    }

    /// Whether any role held ranks at or above `role` (roles are additive).
    /// False for an account with no roles.
    pub fn at_least(&self, role: UserRole) -> bool {
        self.roles.iter().any(|r| r.rank() >= role.rank())
    }
}

#[derive(Debug)]
pub enum AccountError {
    /// Another user has this username, compared by [`username_key`]
    /// (Unicode lowercase, so `Émile` and `émile` are the same name).
    UsernameTaken,
    /// The username is empty, too long or contains control characters.
    InvalidUsername,
    /// The password fails the policy; the message is for the person.
    WeakPassword(String),
    NotFound,
    /// The change would leave no enabled admin.
    LastAdmin,
    Db(rusqlite::Error),
}

impl fmt::Display for AccountError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AccountError::UsernameTaken => write!(f, "that username already exists"),
            AccountError::InvalidUsername => write!(
                f,
                "a username is 1 to {MAX_USERNAME_CHARS} characters, without spaces at either end or control characters"
            ),
            AccountError::WeakPassword(msg) => write!(f, "{msg}"),
            AccountError::NotFound => write!(f, "no such user"),
            AccountError::LastAdmin => write!(
                f,
                "you are the last admin; make someone else an admin first"
            ),
            AccountError::Db(e) => write!(f, "accounts database: {e}"),
        }
    }
}

impl std::error::Error for AccountError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            AccountError::Db(e) => Some(e),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for AccountError {
    fn from(e: rusqlite::Error) -> Self {
        AccountError::Db(e)
    }
}

pub const MAX_USERNAME_CHARS: usize = 64;

pub struct AccountStore {
    conn: Mutex<Connection>,
}

impl AccountStore {
    /// Opens `progress.db` through `db::open` and creates the account tables.
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let mut conn = crate::db::open(path)?;
        crate::db::create_schema(
            &mut conn,
            "CREATE TABLE IF NOT EXISTS users (
                 id TEXT PRIMARY KEY,
                 username TEXT NOT NULL UNIQUE COLLATE NOCASE,
                 username_key TEXT NOT NULL,
                 display_name TEXT NOT NULL,
                 password_hash TEXT,
                 team_id TEXT,
                 created_at INTEGER NOT NULL,
                 disabled INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS user_roles (
                 user_id TEXT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
                 role TEXT NOT NULL CHECK (role IN ('learner', 'admin', 'facilitator')),
                 PRIMARY KEY (user_id, role)
             );",
        )?;
        migrate_username_key(&mut conn)?;
        Ok(AccountStore {
            conn: Mutex::new(conn),
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Creates a user. `password: None` leaves the hash empty (an invited
    /// user who has not chosen one yet); such a user cannot sign in.
    pub fn create_user(
        &self,
        username: &str,
        display_name: &str,
        password: Option<&str>,
        roles: &[UserRole],
    ) -> Result<User, AccountError> {
        if !valid_username(username) {
            return Err(AccountError::InvalidUsername);
        }
        let hash = match password {
            Some(pw) => {
                password::check_policy(pw, username).map_err(AccountError::WeakPassword)?;
                Some(password::hash(pw))
            }
            None => None,
        };
        let user = User {
            id: uuid::Uuid::new_v4().to_string(),
            username: username.to_string(),
            display_name: display_name.to_string(),
            roles: normalise(roles),
            team_id: None,
            created_at: now(),
            disabled: false,
        };
        let mut conn = self.conn();
        // IMMEDIATE takes the write lock up front, so the busy timeout
        // applies instead of a mid-transaction SQLITE_BUSY.
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let inserted = tx.execute(
            "INSERT INTO users (id, username, username_key, display_name, password_hash, team_id, created_at, disabled)
             VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6, 0)",
            params![
                user.id,
                user.username,
                username_key(&user.username),
                user.display_name,
                hash,
                user.created_at
            ],
        );
        match inserted {
            Err(rusqlite::Error::SqliteFailure(e, _))
                if e.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE =>
            {
                return Err(AccountError::UsernameTaken)
            }
            r => r?,
        };
        insert_roles(&tx, &user.id, &user.roles)?;
        tx.commit()?;
        Ok(user)
    }

    /// The user, when `username` exists, has a password, is enabled and
    /// `password` matches. A missing user or one without a password is
    /// checked against a dummy hash, so the time taken does not tell them
    /// apart from a wrong password.
    pub fn verify_password(
        &self,
        username: &str,
        password: &str,
    ) -> Result<Option<User>, AccountError> {
        Ok(self
            .verify_password_hash(username, password)?
            .map(|(user, _)| user))
    }

    /// [`verify_password`](Self::verify_password), also returning the hash
    /// that matched, so a session can be issued only while it is still the
    /// user's password ([`SessionStore::create_if_password`]).
    ///
    /// [`SessionStore::create_if_password`]: session::SessionStore::create_if_password
    pub fn verify_password_hash(
        &self,
        username: &str,
        password: &str,
    ) -> Result<Option<(User, String)>, AccountError> {
        let row: Option<(String, Option<String>)> = self
            .conn()
            .query_row(
                "SELECT id, password_hash FROM users WHERE username_key = ?1",
                [username_key(username)],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let (id, hash) = match row {
            Some((id, Some(hash))) => (id, hash),
            _ => {
                password::verify(password, DUMMY_HASH);
                return Ok(None);
            }
        };
        if !password::verify(password, &hash) {
            return Ok(None);
        }
        Ok(self.get(&id)?.filter(|u| !u.disabled).map(|u| (u, hash)))
    }

    /// Replaces the user's password, after checking the policy, and ends
    /// every session they have and revokes every paired device in the same
    /// transaction: a changed password signs the user out everywhere (a
    /// reset is the "I lost my laptop" path).
    pub fn set_password(&self, user_id: &str, password: &str) -> Result<(), AccountError> {
        let user = self.get(user_id)?.ok_or(AccountError::NotFound)?;
        password::check_policy(password, &user.username).map_err(AccountError::WeakPassword)?;
        let hash = password::hash(password);
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let n = tx.execute(
            "UPDATE users SET password_hash = ?2 WHERE id = ?1",
            params![user_id, hash],
        )?;
        found(n)?;
        end_sessions(&tx, user_id)?;
        revoke_devices(&tx, user_id)?;
        tx.commit()?;
        Ok(())
    }

    /// Whether the user has chosen a password (an invited user has not).
    pub fn has_password(&self, user_id: &str) -> Result<bool, AccountError> {
        let set: Option<bool> = self
            .conn()
            .query_row(
                "SELECT password_hash IS NOT NULL FROM users WHERE id = ?1",
                [user_id],
                |r| r.get(0),
            )
            .optional()?;
        set.ok_or(AccountError::NotFound)
    }

    /// Changes any of the display name, roles and disabled flag in one
    /// transaction, and returns the user as they now are. Refused with
    /// `LastAdmin` when it would leave no enabled admin. Disabling ends
    /// the user's sessions and revokes their devices.
    pub fn update(&self, user_id: &str, change: &UserChange) -> Result<User, AccountError> {
        {
            let mut conn = self.conn();
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let admins_before = usable_admins(&tx)?;
            let exists = tx
                .query_row("SELECT 1 FROM users WHERE id = ?1", [user_id], |_| Ok(()))
                .optional()?
                .is_some();
            if !exists {
                return Err(AccountError::NotFound);
            }
            if let Some(name) = &change.display_name {
                tx.execute(
                    "UPDATE users SET display_name = ?2 WHERE id = ?1",
                    params![user_id, name],
                )?;
            }
            if let Some(roles) = &change.roles {
                tx.execute("DELETE FROM user_roles WHERE user_id = ?1", [user_id])?;
                insert_roles(&tx, user_id, &normalise(roles))?;
            }
            if let Some(disabled) = change.disabled {
                tx.execute(
                    "UPDATE users SET disabled = ?2 WHERE id = ?1",
                    params![user_id, disabled],
                )?;
                if disabled {
                    end_sessions(&tx, user_id)?;
                    revoke_links(&tx, user_id)?;
                    revoke_devices(&tx, user_id)?;
                }
            }
            if admins_before > 0 && usable_admins(&tx)? == 0 {
                // Dropping the transaction rolls the change back.
                return Err(AccountError::LastAdmin);
            }
            tx.commit()?;
        }
        self.get(user_id)?.ok_or(AccountError::NotFound)
    }

    /// Disabling a user also ends every session they have and revokes every
    /// paired device, in the same transaction, so no request is served on
    /// one afterwards, even once they are enabled again.
    pub fn set_disabled(&self, user_id: &str, disabled: bool) -> Result<(), AccountError> {
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let n = tx.execute(
            "UPDATE users SET disabled = ?2 WHERE id = ?1",
            params![user_id, disabled],
        )?;
        found(n)?;
        if disabled {
            end_sessions(&tx, user_id)?;
            revoke_links(&tx, user_id)?;
            revoke_devices(&tx, user_id)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Replaces the user's roles with `roles`.
    pub fn set_roles(&self, user_id: &str, roles: &[UserRole]) -> Result<(), AccountError> {
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let exists = tx
            .query_row("SELECT 1 FROM users WHERE id = ?1", [user_id], |_| Ok(()))
            .optional()?
            .is_some();
        if !exists {
            return Err(AccountError::NotFound);
        }
        tx.execute("DELETE FROM user_roles WHERE user_id = ?1", [user_id])?;
        insert_roles(&tx, user_id, &normalise(roles))?;
        tx.commit()?;
        Ok(())
    }

    pub fn get(&self, user_id: &str) -> Result<Option<User>, AccountError> {
        let conn = self.conn();
        let user = conn
            .query_row(
                &format!("{SELECT_USER} WHERE id = ?1"),
                [user_id],
                user_from_row,
            )
            .optional()?;
        match user {
            Some(mut u) => {
                u.roles = roles_of(&conn, &u.id)?;
                Ok(Some(u))
            }
            None => Ok(None),
        }
    }

    /// Every user, oldest first.
    pub fn list(&self) -> Result<Vec<User>, AccountError> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!("{SELECT_USER} ORDER BY created_at, rowid"))?;
        let mut users = stmt
            .query_map([], user_from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        for u in &mut users {
            u.roles = roles_of(&conn, &u.id)?;
        }
        Ok(users)
    }
}

/// What `AccountStore::update` changes; `None` leaves a field as it is.
#[derive(Debug, Clone, Default)]
pub struct UserChange {
    pub display_name: Option<String>,
    pub roles: Option<Vec<UserRole>>,
    pub disabled: Option<bool>,
}

/// The key usernames are unique by and looked up by: the std Unicode
/// lowercase of the name, so `Émile`/`émile` and `ẞ`/`ß` are one name.
///
/// Known limits: this is lowercase, not full case folding (`SS` and `ß`
/// stay distinct), and there is no Unicode normalisation, so a composed
/// `é` (U+00E9) and a decomposed `e` + U+0301 are different names; NFC
/// would need a new crate.
pub fn username_key(username: &str) -> String {
    username.to_lowercase()
}

/// Adds and fills `users.username_key` in a database made before it
/// existed, then makes it unique. Runs in one IMMEDIATE transaction, so
/// two processes opening the file can't both migrate.
fn migrate_username_key(conn: &mut Connection) -> anyhow::Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let has_key = tx
        .prepare("SELECT 1 FROM pragma_table_info('users') WHERE name = 'username_key'")?
        .exists([])?;
    if !has_key {
        tx.execute("ALTER TABLE users ADD COLUMN username_key TEXT", [])?;
        let rows: Vec<(String, String)> = tx
            .prepare("SELECT id, username FROM users")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_, _>>()?;
        for (id, name) in rows {
            tx.execute(
                "UPDATE users SET username_key = ?2 WHERE id = ?1",
                params![id, username_key(&name)],
            )?;
        }
    }
    tx.execute(
        "CREATE UNIQUE INDEX IF NOT EXISTS users_username_key ON users (username_key)",
        [],
    )
    .map_err(|e| match e {
        rusqlite::Error::SqliteFailure(f, _)
            if f.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            anyhow::anyhow!(
                "two accounts have usernames that differ only in case; rename one before upgrading"
            )
        }
        e => e.into(),
    })?;
    tx.commit()?;
    Ok(())
}

/// Enabled admins who can sign in (a password is set). An admin whose
/// invite is still pending can't take over, so doesn't count.
fn usable_admins(conn: &Connection) -> rusqlite::Result<i64> {
    conn.query_row(
        "SELECT COUNT(*) FROM users u JOIN user_roles r ON r.user_id = u.id
         WHERE r.role = 'admin' AND u.disabled = 0 AND u.password_hash IS NOT NULL",
        [],
        |r| r.get(0),
    )
}

/// Whether `table` exists. The sessions and invites tables belong to
/// other stores; a tool that opened only the accounts may run first.
fn has_table(conn: &Connection, table: &str) -> rusqlite::Result<bool> {
    Ok(conn
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1",
            [table],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

/// Deletes every session of `user_id`.
fn end_sessions(conn: &Connection, user_id: &str) -> rusqlite::Result<()> {
    if has_table(conn, "sessions")? {
        conn.execute("DELETE FROM sessions WHERE user_id = ?1", [user_id])?;
    }
    Ok(())
}

/// Revokes every paired device of `user_id`: on a password change or
/// reset, and on disabling. Re-enabling a user does not bring a revoked
/// device back; it pairs again.
pub(crate) fn revoke_devices(conn: &Connection, user_id: &str) -> rusqlite::Result<()> {
    if has_table(conn, "devices")? {
        conn.execute(
            "UPDATE devices SET revoked = 1 WHERE user_id = ?1",
            [user_id],
        )?;
    }
    Ok(())
}

/// Deletes `user_id`'s unused invite and reset links, so re-enabling a
/// user doesn't bring an old link back to life.
fn revoke_links(conn: &Connection, user_id: &str) -> rusqlite::Result<()> {
    if has_table(conn, "invites")? {
        conn.execute(
            "DELETE FROM invites WHERE user_id = ?1 AND used_at IS NULL",
            [user_id],
        )?;
    }
    Ok(())
}

const SELECT_USER: &str =
    "SELECT id, username, display_name, team_id, created_at, disabled FROM users";

fn user_from_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<User> {
    Ok(User {
        id: r.get(0)?,
        username: r.get(1)?,
        display_name: r.get(2)?,
        roles: Vec::new(),
        team_id: r.get(3)?,
        created_at: r.get(4)?,
        disabled: r.get(5)?,
    })
}

fn roles_of(conn: &Connection, user_id: &str) -> rusqlite::Result<Vec<UserRole>> {
    let mut stmt = conn.prepare("SELECT role FROM user_roles WHERE user_id = ?1")?;
    let names = stmt
        .query_map([user_id], |r| r.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    // The CHECK constraint keeps unknown names out.
    let roles: Vec<UserRole> = names.iter().filter_map(|n| UserRole::parse(n)).collect();
    Ok(normalise(&roles))
}

fn insert_roles(conn: &Connection, user_id: &str, roles: &[UserRole]) -> rusqlite::Result<()> {
    for role in roles {
        conn.execute(
            "INSERT INTO user_roles (user_id, role) VALUES (?1, ?2)",
            params![user_id, role.as_str()],
        )?;
    }
    Ok(())
}

fn normalise(roles: &[UserRole]) -> Vec<UserRole> {
    let mut roles = roles.to_vec();
    roles.sort();
    roles.dedup();
    roles
}

fn found(rows: usize) -> Result<(), AccountError> {
    if rows == 0 {
        Err(AccountError::NotFound)
    } else {
        Ok(())
    }
}

fn valid_username(u: &str) -> bool {
    let n = u.chars().count();
    (1..=MAX_USERNAME_CHARS).contains(&n) && u.trim() == u && !u.chars().any(char::is_control)
}

/// An Argon2id hash, with the real parameters, of a random value that was
/// discarded. A lookup that finds no usable hash verifies against it, so it
/// costs the same as a wrong password.
const DUMMY_HASH: &str =
    "$argon2id$v=19$m=19456,t=2,p=1$nzg9oeWlAp2fB2QwLFsHPQ$vgi5gEu8ShHj79IlWNoXj5bGsAR+MnLPG6HUhg5xNMY";

fn now() -> i64 {
    unix_seconds(std::time::SystemTime::now())
}

/// `t` as whole seconds since the Unix epoch (0 before it).
pub fn unix_seconds(t: std::time::SystemTime) -> i64 {
    t.duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Where sessions and the login rate limiter get the time, so tests can
/// move it.
pub trait Clock: Send + Sync {
    fn now(&self) -> std::time::SystemTime;
}

/// The real time.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> std::time::SystemTime {
        std::time::SystemTime::now()
    }
}

/// A clock that only moves when told to (tests).
pub struct ManualClock(Mutex<std::time::SystemTime>);

impl ManualClock {
    pub fn new(start: std::time::SystemTime) -> Self {
        ManualClock(Mutex::new(start))
    }

    pub fn advance(&self, by: std::time::Duration) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) += by;
    }
}

impl Clock for ManualClock {
    fn now(&self) -> std::time::SystemTime {
        *self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[cfg(test)]
mod dummy_hash_tests {
    use super::{password, DUMMY_HASH};
    use argon2::password_hash::PasswordHash;

    /// The timing-parity guard: a lookup with no usable hash verifies
    /// against DUMMY_HASH, which must parse (or verify would return at once).
    #[test]
    fn dummy_hash_parses() {
        assert!(PasswordHash::new(DUMMY_HASH).is_ok());
        assert!(!password::verify("x", DUMMY_HASH));
    }
}

#[cfg(test)]
mod role_rank_tests {
    use super::{User, UserRole};
    use UserRole::{Admin, Facilitator, Learner};

    fn user(roles: &[UserRole]) -> User {
        User {
            id: "u".into(),
            username: "u".into(),
            display_name: "u".into(),
            roles: roles.to_vec(),
            team_id: None,
            created_at: 0,
            disabled: false,
        }
    }

    /// Roles are additive: rank learner 0 < facilitator 1 < admin 2, and a
    /// person is "at least R" when any role they hold ranks at or above R.
    #[test]
    fn at_least_is_additive() {
        assert_eq!(
            (Learner.rank(), Facilitator.rank(), Admin.rank()),
            (0, 1, 2)
        );
        // (roles, at least learner, facilitator, admin)
        let cases: &[(&[UserRole], [bool; 3])] = &[
            (&[], [false, false, false]),
            (&[Learner], [true, false, false]),
            (&[Facilitator], [true, true, false]),
            (&[Learner, Facilitator], [true, true, false]),
            (&[Admin], [true, true, true]),
            (&[Learner, Admin], [true, true, true]),
            (&[Admin, Facilitator], [true, true, true]),
            (&[Learner, Admin, Facilitator], [true, true, true]),
        ];
        for (roles, want) in cases {
            let u = user(roles);
            let got = [
                u.at_least(Learner),
                u.at_least(Facilitator),
                u.at_least(Admin),
            ];
            assert_eq!(&got, want, "{roles:?}");
        }
    }
}
