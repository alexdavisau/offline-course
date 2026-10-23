//! The executor seam (Plan 2c): how a check or Run executes Python and SQL.
//!
//! All interpretation is shared: the fail-line protocol in
//! [`super::command::interpret`], row comparison in [`super::sql`] and the
//! SQL Run layout in [`super::sqlrun`]. Only the execution differs:
//! [`NativeExec`] (the `local` build) runs `python3` as a child process and
//! SQL through rusqlite in-process; [`NoExec`] runs nothing; the sandbox's
//! executor (`crate::sandbox::SandboxExec`) runs them inside python.wasm.

use std::path::Path;
use std::time::Instant;

use super::command::ProcessOutput;
use super::sqlrun::SqlRunOutput;
use super::CheckContext;

/// A `sql_rows` cell, as it is compared (R4). Only a NULL and a blob are
/// told apart from the rest: integers, reals and text compare by their
/// rendered text (`sql::render_real`, `sql::render_text`), so `'20'` still
/// matches `20` and `'20.0'` matches `20`, but the text `'NULL'` is not a
/// NULL and a blob matches only the same bytes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SqlValue {
    Null,
    Scalar(String),
    Blob(Vec<u8>),
}

/// The result columns and typed rows of a `sql_rows` query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<SqlValue>>,
}

/// Why a `sql_rows` query gave no rows to compare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SqlFailure {
    /// The executor can't run SQL at all (a learner-readable reason).
    Unavailable(String),
    /// The SQL engine couldn't be opened.
    Engine(String),
    /// The lesson's seed failed: SQLite's message, one line.
    Seed(String),
    /// The learner's query failed: SQLite's message, one line, without the
    /// query echoed back.
    Query(String),
    /// The deadline passed (`sql::SQL_DEADLINE`).
    TooLong,
    /// More than `sql::ROW_CAP` rows.
    TooManyRows,
}

/// Runs Python and SQL for checks and Run.
pub trait Exec: Sync {
    /// Runs `python3 <script> <args…>` in the working copy, with the
    /// environment of a `command` check. `script` is absolute.
    fn python(
        &self,
        ctx: &CheckContext,
        script: &Path,
        args: &[String],
        timeout_secs: u64,
    ) -> Result<ProcessOutput, String>;

    /// The deadline a `python` check with `timeout_secs` actually gets here,
    /// which its timeout message names: the executor may cap it.
    fn check_secs(&self, timeout_secs: u64) -> u64 {
        timeout_secs
    }

    /// Sets the instant by which every run this executor starts from now
    /// on must have ended (a goals check's [`super::CHECK_BUDGET`]), or
    /// clears it with `None`, and returns the one it replaces. The
    /// server's sandbox stops a run at it and gives back its slot; the
    /// default ignores it, and the goals check still fails every goal past
    /// it.
    fn set_deadline(&self, deadline: Option<Instant>) -> Option<Instant> {
        let _ = deadline;
        None
    }

    /// The learner's files, when this executor holds them itself rather
    /// than reading them from `ctx.work_dir`: each relative, `/`-separated
    /// name with its bytes. The server's sandbox does (its `ctx.work_dir` is
    /// the module's lesson folder, holding the starters), so SQL checks and
    /// Run read the learner's own files there. `None`, the default: read
    /// them from `ctx.work_dir`.
    fn work_files(&self) -> Option<&[(String, Vec<u8>)]> {
        None
    }

    /// Whether a `command` check and a `[run] cmd` may start a program on
    /// this host. Only the local app's [`NativeExec`] says yes, so on the
    /// server they are refused whatever the build holds, even if a lesson
    /// that has one got past the gate (`check::runs_on_server`).
    fn runs_host_programs(&self) -> bool {
        false
    }

    /// The Python Run button: runs the working copy's `file` (relative to
    /// it) as `python3 <file>` would, with no arguments, for at most
    /// `timeout_secs`. Paths in the output name the learner's files as they
    /// know them (`File "main.py"`). A file that is missing, or that is
    /// reached through a symbolic link, comes back as a Run that failed
    /// with that reason, not as an error.
    fn python_run(
        &self,
        ctx: &CheckContext,
        file: &str,
        timeout_secs: u64,
    ) -> Result<ProcessOutput, String>;

    /// Loads `seed_sql` into a fresh in-memory database and runs
    /// `query_sql`, hardened (`sql::harden`).
    fn sql(
        &self,
        ctx: &CheckContext,
        seed_sql: &str,
        query_sql: &str,
    ) -> Result<SqlResult, SqlFailure>;

    /// The SQL Run button: loads `seed_sql`, then runs `script_sql` as the
    /// `sqlite3` CLI would, stopping at the first error or after
    /// `timeout_secs`. `echo` records each input chunk, like `.echo on`.
    fn sql_run(
        &self,
        ctx: &CheckContext,
        seed_sql: &str,
        script_sql: &str,
        echo: bool,
        timeout_secs: u64,
    ) -> Result<SqlRunOutput, String>;
}

/// Runs nothing: every operation is refused with "Do this in the local app".
pub struct NoExec;

impl Exec for NoExec {
    fn python(
        &self,
        _: &CheckContext,
        _: &Path,
        _: &[String],
        _: u64,
    ) -> Result<ProcessOutput, String> {
        Err(crate::process::LOCAL_ONLY.to_string())
    }

    fn python_run(&self, _: &CheckContext, _: &str, _: u64) -> Result<ProcessOutput, String> {
        Err(crate::process::LOCAL_ONLY.to_string())
    }

    fn sql(&self, _: &CheckContext, _: &str, _: &str) -> Result<SqlResult, SqlFailure> {
        Err(SqlFailure::Unavailable(
            crate::process::LOCAL_ONLY.to_string(),
        ))
    }

    fn sql_run(
        &self,
        _: &CheckContext,
        _: &str,
        _: &str,
        _: bool,
        _: u64,
    ) -> Result<SqlRunOutput, String> {
        Err(crate::process::LOCAL_ONLY.to_string())
    }
}

/// Today's local behaviour: `python3` as a child process (the `command`
/// check's environment and caps) and rusqlite in-process.
#[cfg(feature = "local")]
pub struct NativeExec;

#[cfg(feature = "local")]
impl Exec for NativeExec {
    fn runs_host_programs(&self) -> bool {
        true
    }

    fn python(
        &self,
        ctx: &CheckContext,
        script: &Path,
        args: &[String],
        timeout_secs: u64,
    ) -> Result<ProcessOutput, String> {
        let mut cmd = vec!["python3".to_string(), script.to_string_lossy().into_owned()];
        cmd.extend(args.iter().cloned());
        super::command::run_process(&cmd, timeout_secs, ctx)
    }

    fn python_run(
        &self,
        ctx: &CheckContext,
        file: &str,
        timeout_secs: u64,
    ) -> Result<ProcessOutput, String> {
        // `python3` would follow a link out of the working copy.
        let path = match super::files::safe_join_existing(ctx.work_dir, file) {
            Ok(p) => p,
            Err(why) => return Ok(super::sqlrun::learner_error(why)),
        };
        if !path.exists() {
            return Ok(super::sqlrun::learner_error(format!(
                "{file} doesn't exist yet"
            )));
        }
        self.python(ctx, &path, &[], timeout_secs)
    }

    fn sql(
        &self,
        _: &CheckContext,
        seed_sql: &str,
        query_sql: &str,
    ) -> Result<SqlResult, SqlFailure> {
        super::sql::native_rows(seed_sql, query_sql)
    }

    fn sql_run(
        &self,
        _: &CheckContext,
        seed_sql: &str,
        script_sql: &str,
        echo: bool,
        timeout_secs: u64,
    ) -> Result<SqlRunOutput, String> {
        super::sqlrun::native_run(seed_sql, script_sql, echo, timeout_secs)
    }
}

/// The executor of this build when nothing else is chosen: [`NativeExec`]
/// with the `local` feature, otherwise [`NoExec`].
pub fn default_exec() -> &'static dyn Exec {
    #[cfg(feature = "local")]
    {
        &NativeExec
    }
    #[cfg(not(feature = "local"))]
    {
        &NoExec
    }
}
