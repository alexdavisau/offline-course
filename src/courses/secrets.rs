//! Server secrets (Plan 2e, Q4): one owner-only file per secret in
//! `{data}/secrets/` (0700 folder, 0600 files), outside `progress.db` and
//! `trainer backup`. A source's GitHub token is `source-<id>`; the Kuma
//! push URL is `update-check-push-url`.
//!
//! A secret is read from its file at each use (less one trailing newline,
//! which a file set by hand ends in), so `trainer secret set`
//! takes effect without a restart (E39). Its value never reaches a log
//! line, an error or a response: [`Secret`]'s `Debug` and `Display` print
//! `[secret]`, and the only way to the value is [`Secret::expose`].

use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use std::sync::Arc;

use anyhow::{bail, Context};
use serde::{Deserialize, Serialize};

use crate::accounts::{unix_seconds, Clock, SystemClock};

/// A secret value. It prints as `[secret]`, however it is printed.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Secret(value.into())
    }

    /// The value, for the one place that sends it (an `Authorization`
    /// header, the push request). Never log or return it.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[secret]")
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[secret]")
    }
}

/// When a secret was set and by whom (`None`: at the command line).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretMeta {
    pub set_at: i64,
    pub set_by: Option<String>,
}

/// The `{data}/secrets` folder.
#[derive(Clone)]
pub struct SecretStore {
    dir: PathBuf,
    /// Where `set_at` comes from: the server's clock (tests inject one).
    clock: Arc<dyn Clock>,
}

impl fmt::Debug for SecretStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SecretStore")
            .field("dir", &self.dir)
            .finish()
    }
}

/// Whether `name` can name a secret file: 1–64 of `a-z`, `0-9` and `-`,
/// not starting with `-`. Nothing else can reach the folder's path.
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with('-')
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Refuses `path` when anyone but its owner can read, write or enter it,
/// or when it is a link.
fn owner_only(path: &Path) -> anyhow::Result<()> {
    let meta =
        fs::symlink_metadata(path).with_context(|| format!("cannot check {}", path.display()))?;
    if meta.file_type().is_symlink() {
        bail!(
            "{} is a symbolic link; secrets must be real files",
            path.display()
        );
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = meta.permissions().mode() & 0o777;
        if mode & 0o077 != 0 {
            bail!(
                "{} is open to other users (mode {mode:o}); make it owner-only (chmod {} {})",
                path.display(),
                if meta.is_dir() { "700" } else { "600" },
                path.display()
            );
        }
    }
    Ok(())
}

impl SecretStore {
    /// Opens `{data_dir}/secrets`, creating it (0700) if it is missing.
    /// Refused when the folder or any file in it can be read by anyone but
    /// its owner (§3.12): `serve` doesn't start.
    pub fn open(data_dir: &Path) -> anyhow::Result<Self> {
        let dir = data_dir.join("secrets");
        match fs::symlink_metadata(&dir) {
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let mut b = fs::DirBuilder::new();
                b.recursive(true);
                #[cfg(unix)]
                std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
                b.create(&dir)
                    .with_context(|| format!("cannot create {}", dir.display()))?;
            }
            Err(e) => return Err(e).with_context(|| format!("cannot check {}", dir.display())),
        }
        owner_only(&dir)?;
        if !fs::symlink_metadata(&dir)?.is_dir() {
            bail!("{} is not a folder", dir.display());
        }
        for e in fs::read_dir(&dir).with_context(|| format!("cannot read {}", dir.display()))? {
            owner_only(&e?.path())?;
        }
        Ok(SecretStore {
            dir,
            clock: Arc::new(SystemClock),
        })
    }

    /// This store, taking `set_at` from `clock` (`ServerState.clock`).
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    fn path(&self, name: &str, suffix: &str) -> anyhow::Result<PathBuf> {
        if !valid_name(name) {
            bail!("{name:?} isn't a secret name (a-z, 0-9 and -)");
        }
        Ok(self.dir.join(format!("{name}{suffix}")))
    }

    /// Stores `value` as `name`, replacing any value before it, with when
    /// and by whom (`None`: the command line). Each file is written to a
    /// temporary file (0600) and renamed into place, so a reader sees the
    /// old value or the new one, never part of one.
    pub fn set(&self, name: &str, value: &Secret, by: Option<&str>) -> anyhow::Result<()> {
        let meta = SecretMeta {
            set_at: unix_seconds(self.clock.now()),
            set_by: by.map(str::to_string),
        };
        self.write(&self.path(name, "")?, value.expose().as_bytes())?;
        self.write(
            &self.path(name, ".meta")?,
            serde_json::to_string(&meta)?.as_bytes(),
        )
    }

    fn write(&self, dest: &Path, bytes: &[u8]) -> anyhow::Result<()> {
        let tmp = self.dir.join(format!(".tmp-{}", uuid::Uuid::new_v4()));
        let written = (|| -> io::Result<()> {
            let mut o = fs::OpenOptions::new();
            o.write(true).create_new(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
            let mut f = o.open(&tmp)?;
            f.write_all(bytes)?;
            f.sync_all()?;
            fs::rename(&tmp, dest)
        })();
        if written.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        // The error names the file, never the value.
        written.with_context(|| format!("cannot write {}", dest.display()))
    }

    /// The secret `name`, read from its file now, or `None` when it isn't
    /// set. A file anyone else can read is an error, never a value.
    pub fn get(&self, name: &str) -> anyhow::Result<Option<Secret>> {
        let path = self.path(name, "")?;
        match fs::symlink_metadata(&path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e).with_context(|| format!("cannot check {}", path.display())),
            Ok(_) => owner_only(&path)?,
        }
        let mut value =
            fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))?;
        // A file set by hand (`echo token > …`) ends in one newline that is
        // no part of the secret; it would break an `Authorization` header.
        if value.ends_with("\r\n") {
            value.truncate(value.len() - 2);
        } else if value.ends_with('\n') {
            value.pop();
        }
        Ok(Some(Secret(value)))
    }

    /// Removes the secret `name` and its record; not set is fine.
    pub fn clear(&self, name: &str) -> anyhow::Result<()> {
        for suffix in ["", ".meta"] {
            let path = self.path(name, suffix)?;
            match fs::remove_file(&path) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => {
                    return Err(e).with_context(|| format!("cannot remove {}", path.display()))
                }
            }
        }
        Ok(())
    }

    /// When `name` was set and by whom, or `None` when it isn't set.
    pub fn meta(&self, name: &str) -> anyhow::Result<Option<SecretMeta>> {
        let value = self.path(name, "")?;
        match fs::symlink_metadata(&value) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e).with_context(|| format!("cannot check {}", value.display())),
            Ok(_) => owner_only(&value)?,
        }
        let path = self.path(name, ".meta")?;
        match fs::read_to_string(&path) {
            Ok(s) => Ok(Some(serde_json::from_str(&s)?)),
            // Set by hand, without a record.
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Some(SecretMeta {
                set_at: 0,
                set_by: None,
            })),
            Err(e) => Err(e).with_context(|| format!("cannot read {}", path.display())),
        }
    }
}

/// What `trainer secret set` and `clear` may name: the Kuma push URL only
/// (E11). A source's token is set on its page.
fn cli_name(name: &str) -> anyhow::Result<()> {
    if name != super::updates::PUSH_SECRET {
        bail!(
            "trainer secret takes {}; a source's token is set on its page",
            super::updates::PUSH_SECRET
        );
    }
    Ok(())
}

/// The `cm_log` row of a secret set or cleared at the command line.
fn cli_audit(data_dir: &Path, action: &str, name: &str) -> anyhow::Result<()> {
    let store = super::CourseStore::open(&data_dir.join("progress.db"), Arc::new(SystemClock))?;
    store
        .append_log(&super::LogEntry {
            actor: None,
            action,
            course_id: None,
            source_id: None,
            outcome: "ok",
            data: serde_json::json!({ "name": name, "with": "command line" }),
        })
        .map_err(|e| {
            anyhow::anyhow!("the secret is changed, but its log row wasn't written: {e}")
        })?;
    Ok(())
}

/// `trainer secret set <name> --data-dir D`: stores `value` (read from
/// standard input, never echoed) as `name`, the only way to set the push
/// URL (E11), checked first, and logs it in `cm_log`. No error repeats
/// the value.
pub fn cli_set(data_dir: &Path, name: &str, value: &str) -> anyhow::Result<()> {
    cli_name(name)?;
    super::updates::check_push_url(value).map_err(|why| anyhow::anyhow!("not stored: {why}"))?;
    SecretStore::open(data_dir)?.set(name, &Secret::new(value), None)?;
    cli_audit(data_dir, "secret_set", name)
}

/// `trainer secret clear <name> --data-dir D`: removes it (not set is
/// fine) and logs it in `cm_log`.
pub fn cli_clear(data_dir: &Path, name: &str) -> anyhow::Result<()> {
    cli_name(name)?;
    SecretStore::open(data_dir)?.clear(name)?;
    cli_audit(data_dir, "secret_clear", name)
}
