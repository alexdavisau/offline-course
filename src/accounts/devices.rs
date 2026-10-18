//! Paired devices (design §3.11): pairing keys and device tokens.
//!
//! A signed-in user asks for a pairing key, types it into the local app,
//! and the local app trades it for a device token. The key and the token
//! go to their holder once; the tables keep only their SHA-256 digests.

use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::Serialize;

use super::token::{digest, new_secret};
use super::{unix_seconds, Clock};

/// How long a pairing key works: 10 minutes.
pub const PAIRING_KEY_TTL_SECS: i64 = 10 * 60;
/// Unused, unexpired keys a user may hold at once.
pub const MAX_LIVE_KEYS: i64 = 5;
/// Characters in a key (Crockford base32, 5 bits each: 50 bits).
pub const PAIRING_KEY_CHARS: usize = 10;
/// The longest device name kept.
pub const MAX_DEVICE_NAME_CHARS: usize = 64;
/// `last_seen` is written at most this often per device.
const SEEN_EVERY_SECS: i64 = 60;

/// Crockford's base32 alphabet: no I, L, O or U.
const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// A paired device as its owner sees it. The token is never here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Device {
    /// The server's id for this pairing.
    pub id: String,
    pub user_id: String,
    /// The local install's own id (`{data}/device_id`).
    pub client_device_id: String,
    pub name: String,
    /// Unix seconds.
    pub created_at: i64,
    /// Unix seconds: the last sync, to the minute.
    pub last_seen: i64,
    pub revoked: bool,
}

#[derive(Debug)]
pub enum DeviceError {
    /// The user already holds [`MAX_LIVE_KEYS`] live keys.
    TooManyKeys,
    Db(rusqlite::Error),
}

impl fmt::Display for DeviceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeviceError::TooManyKeys => write!(
                f,
                "You already have {MAX_LIVE_KEYS} pairing keys waiting. Use one, or wait 10 minutes."
            ),
            DeviceError::Db(e) => write!(f, "devices database: {e}"),
        }
    }
}

impl std::error::Error for DeviceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DeviceError::Db(e) => Some(e),
            DeviceError::TooManyKeys => None,
        }
    }
}

impl From<rusqlite::Error> for DeviceError {
    fn from(e: rusqlite::Error) -> Self {
        DeviceError::Db(e)
    }
}

pub struct DeviceStore {
    conn: Mutex<Connection>,
    clock: Arc<dyn Clock>,
}

const DEVICE_COLUMNS: &str = "id, user_id, client_device_id, name, created_at, last_seen, revoked";

fn device_row(r: &rusqlite::Row) -> rusqlite::Result<Device> {
    Ok(Device {
        id: r.get(0)?,
        user_id: r.get(1)?,
        client_device_id: r.get(2)?,
        name: r.get(3)?,
        created_at: r.get(4)?,
        last_seen: r.get(5)?,
        revoked: r.get(6)?,
    })
}

impl DeviceStore {
    /// Opens `progress.db` through `db::open` and creates the pairing-key
    /// and device tables.
    pub fn open(path: &Path, clock: Arc<dyn Clock>) -> anyhow::Result<Self> {
        let mut conn = crate::db::open(path)?;
        crate::db::create_schema(
            &mut conn,
            "CREATE TABLE IF NOT EXISTS pairing_keys (
                 id_digest TEXT PRIMARY KEY,
                 user_id TEXT NOT NULL,
                 created_at INTEGER NOT NULL,
                 expires_at INTEGER NOT NULL,
                 used_at INTEGER
             );
             CREATE INDEX IF NOT EXISTS pairing_keys_user ON pairing_keys (user_id);
             CREATE TABLE IF NOT EXISTS devices (
                 id TEXT PRIMARY KEY,
                 user_id TEXT NOT NULL,
                 client_device_id TEXT NOT NULL,
                 name TEXT NOT NULL,
                 token_digest TEXT NOT NULL UNIQUE,
                 created_at INTEGER NOT NULL,
                 last_seen INTEGER NOT NULL,
                 revoked INTEGER NOT NULL DEFAULT 0
             );
             CREATE INDEX IF NOT EXISTS devices_user ON devices (user_id);",
        )?;
        Ok(DeviceStore {
            conn: Mutex::new(conn),
            clock,
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn now(&self) -> i64 {
        unix_seconds(self.clock.now())
    }

    /// A fresh single-use key for `user_id`, shown grouped (`ABCDE-FGHJK`),
    /// and when it expires (Unix seconds). Refused while the user holds
    /// [`MAX_LIVE_KEYS`] live ones. Only the digest is stored.
    pub fn new_pairing_key(&self, user_id: &str) -> Result<(String, i64), DeviceError> {
        let now = self.now();
        let key = random_key();
        let expires_at = now + PAIRING_KEY_TTL_SECS;
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "DELETE FROM pairing_keys WHERE expires_at <= ?1 OR used_at IS NOT NULL",
            [now],
        )?;
        let live: i64 = tx.query_row(
            "SELECT COUNT(*) FROM pairing_keys WHERE user_id = ?1",
            [user_id],
            |r| r.get(0),
        )?;
        if live >= MAX_LIVE_KEYS {
            return Err(DeviceError::TooManyKeys);
        }
        tx.execute(
            "INSERT INTO pairing_keys (id_digest, user_id, created_at, expires_at, used_at)
             VALUES (?1, ?2, ?3, ?4, NULL)",
            params![digest(&key), user_id, now, expires_at],
        )?;
        tx.commit()?;
        Ok((grouped(&key), expires_at))
    }

    /// Uses up the key `typed` names, however it was typed (any case,
    /// with or without the dash, `O` for `0`, `I` or `L` for `1`), and
    /// returns its user. `None` for an unknown, used or expired key.
    pub fn consume_key(&self, typed: &str) -> Result<Option<String>, DeviceError> {
        let Some(key) = normalise_key(typed) else {
            return Ok(None);
        };
        Ok(self
            .conn()
            .query_row(
                "UPDATE pairing_keys SET used_at = ?2
                 WHERE id_digest = ?1 AND used_at IS NULL AND expires_at > ?2
                 RETURNING user_id",
                params![digest(&key), self.now()],
                |r| r.get(0),
            )
            .optional()?)
    }

    /// Pairs a device to `user_id` and returns its token (once; only the
    /// digest is kept). An earlier pairing of the same local install
    /// (`client_device_id`) to the same user is revoked: re-pairing
    /// replaces it.
    pub fn add(
        &self,
        user_id: &str,
        client_device_id: &str,
        name: &str,
    ) -> Result<(String, Device), DeviceError> {
        let now = self.now();
        let token = new_secret();
        let device = Device {
            id: uuid::Uuid::new_v4().to_string(),
            user_id: user_id.to_string(),
            client_device_id: client_device_id.to_string(),
            name: name.to_string(),
            created_at: now,
            last_seen: now,
            revoked: false,
        };
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "UPDATE devices SET revoked = 1 WHERE user_id = ?1 AND client_device_id = ?2",
            params![user_id, client_device_id],
        )?;
        tx.execute(
            "INSERT INTO devices
             (id, user_id, client_device_id, name, token_digest, created_at, last_seen, revoked)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6, 0)",
            params![
                device.id,
                user_id,
                client_device_id,
                name,
                digest(&token),
                now
            ],
        )?;
        tx.commit()?;
        Ok((token, device))
    }

    /// The live (unrevoked) device `token` belongs to. Use moves its
    /// `last_seen`: on first use, then at most once a minute. Whether its user may
    /// still sync is the caller's question.
    pub fn authenticate(&self, token: &str) -> Result<Option<Device>, DeviceError> {
        let now = self.now();
        let conn = self.conn();
        let device = conn
            .query_row(
                &format!(
                    "SELECT {DEVICE_COLUMNS} FROM devices WHERE token_digest = ?1 AND revoked = 0"
                ),
                [digest(token)],
                device_row,
            )
            .optional()?;
        let Some(mut device) = device else {
            return Ok(None);
        };
        // The first use is always written, so "not synced yet" is exact.
        let first_use = device.last_seen == device.created_at;
        if first_use || now - device.last_seen >= SEEN_EVERY_SECS {
            conn.execute(
                "UPDATE devices SET last_seen = ?2 WHERE id = ?1",
                params![device.id, now.max(device.created_at + 1)],
            )?;
            device.last_seen = now.max(device.created_at + 1);
        }
        Ok(Some(device))
    }

    /// The user's devices, live ones first, newest first.
    pub fn list(&self, user_id: &str) -> Result<Vec<Device>, DeviceError> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT {DEVICE_COLUMNS} FROM devices WHERE user_id = ?1
             ORDER BY revoked, created_at DESC, rowid DESC"
        ))?;
        let rows = stmt
            .query_map([user_id], device_row)?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// Revokes `device_id` if it is `user_id`'s; `false` when it is not
    /// theirs (or does not exist). Revoking twice is fine.
    pub fn revoke(&self, user_id: &str, device_id: &str) -> Result<bool, DeviceError> {
        let n = self.conn().execute(
            "UPDATE devices SET revoked = 1 WHERE id = ?1 AND user_id = ?2",
            params![device_id, user_id],
        )?;
        Ok(n == 1)
    }
}

/// [`PAIRING_KEY_CHARS`] random Crockford base32 characters. Each comes
/// from one random byte's low 5 bits, which are uniform.
fn random_key() -> String {
    let mut bytes = [0u8; PAIRING_KEY_CHARS];
    getrandom::fill(&mut bytes).expect("the OS random source is available");
    bytes
        .iter()
        .map(|b| char::from(CROCKFORD[usize::from(b & 0x1f)]))
        .collect()
}

/// `ABCDEFGHJK` as `ABCDE-FGHJK`, easier to read out and type.
fn grouped(key: &str) -> String {
    let (a, b) = key.split_at(PAIRING_KEY_CHARS / 2);
    format!("{a}-{b}")
}

/// The canonical key for what was typed: dashes and spaces dropped, upper
/// case, `O` read as `0` and `I`/`L` as `1` (Crockford). `None` unless
/// that leaves exactly [`PAIRING_KEY_CHARS`] alphabet characters.
pub fn normalise_key(typed: &str) -> Option<String> {
    let key: String = typed
        .chars()
        .filter(|c| *c != '-' && !c.is_whitespace())
        .map(|c| match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        })
        .collect();
    let valid = key.len() == PAIRING_KEY_CHARS && key.bytes().all(|b| CROCKFORD.contains(&b));
    valid.then_some(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_crockford_and_typed_forms_normalise() {
        let key = random_key();
        assert_eq!(key.len(), PAIRING_KEY_CHARS);
        assert!(key.bytes().all(|b| CROCKFORD.contains(&b)));
        let shown = grouped(&key);
        assert_eq!(normalise_key(&shown).as_deref(), Some(key.as_str()));
        assert_eq!(
            normalise_key(&shown.to_lowercase()).as_deref(),
            Some(key.as_str())
        );
        assert_eq!(normalise_key("abcde fghjo").as_deref(), Some("ABCDEFGHJ0"));
        assert_eq!(normalise_key("1lI00-OOOOO").as_deref(), Some("1110000000"));
        assert_eq!(normalise_key("ABCDE-FGHJ"), None);
        assert_eq!(normalise_key("ABCDE-FGHJU"), None);
        assert_eq!(normalise_key(""), None);
    }
}
