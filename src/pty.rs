//! Pseudo-terminal sessions. Ending what runs on one is `crate::platform::process`'s job.

use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{anyhow, Context};

use crate::platform::process::ProcessTree;
use crate::process::{allowlisted, spawn_lock};
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};

/// How often `wait` polls for exit. Polling (rather than a blocking wait that
/// holds the child) keeps `kill` usable from another thread at any time.
const WAIT_POLL: Duration = Duration::from_millis(20);

/// How long `kill` waits after SIGHUP before sending SIGKILL (on Windows,
/// for the terminated Job Object to empty).
const KILL_GRACE: Duration = Duration::from_millis(300);

use crate::platform::shell::course_path;
/// The course shell lives with the rest of what differs by OS.
pub use crate::platform::shell::{course_shell, CourseShell, ShellKind};

/// The environment for a lesson's terminal or Neovim, built from an allowlist
/// rather than inherited (see `crate::process::allowlisted`): EDITOR and VISUAL, which put zsh
/// in vi mode, ENV, CDPATH, PROMPT_COMMAND, CLICOLOR_FORCE and the rest are
/// dropped. TERM, COLORTERM (xterm.js draws 24-bit colour, so Neovim's
/// `termguicolors` detection is the same on every machine), SHELL, PATH and,
/// for a shell, PS1 are set; readline's INPUTRC is emptied, macOS bash's zsh
/// notice silenced, and HISTFILE points at /dev/null so the learner's real
/// history is never written.
pub fn clean_env(
    shell: &CourseShell,
    prompt: bool,
    keep_prefixes: &[&str],
) -> Vec<(String, String)> {
    let mut env = allowlisted(keep_prefixes);
    let mut set = |k: &str, v: &str| env.push((k.to_string(), v.to_string()));
    set("TERM", "xterm-256color");
    set("COLORTERM", "truecolor");
    set("SHELL", &shell.program);
    set("PATH", &course_path());
    set("INPUTRC", "/dev/null");
    set("BASH_SILENCE_DEPRECATION_WARNING", "1");
    set("HISTFILE", "/dev/null");
    if prompt {
        set("PS1", shell.prompt());
    }
    env
}

/// A child process attached to a pseudo-terminal. Shareable across threads:
/// one thread may block in `wait` while another calls `kill` or `resize`.
/// Dropping a session kills whatever still runs on it and reaps the child.
pub struct PtySession {
    master: Mutex<Box<dyn MasterPty + Send>>,
    child: Mutex<Box<dyn Child + Send + Sync>>,
    /// The child, its group and every process on this terminal (its
    /// background jobs), for `kill`.
    tree: Option<ProcessTree>,
    reader: Arc<Mutex<Box<dyn Read + Send>>>,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
}

impl PtySession {
    /// Spawns `cmd` (program then arguments) in `cwd` on a new `cols`×`rows`
    /// terminal, with the app's own environment plus `TERM`. For tests only:
    /// lessons use `spawn_clean`, so nothing of the app's environment leaks.
    pub fn spawn_inherit_env_for_tests(
        cmd: &[String],
        cwd: &Path,
        cols: u16,
        rows: u16,
    ) -> anyhow::Result<Self> {
        Self::spawn_inner(cmd, cwd, cols, rows, None)
    }

    /// As `spawn_inherit_env_for_tests`, but the child gets exactly `env` and nothing inherited
    /// (see `clean_env`).
    pub fn spawn_clean(
        cmd: &[String],
        cwd: &Path,
        cols: u16,
        rows: u16,
        env: &[(String, String)],
    ) -> anyhow::Result<Self> {
        Self::spawn_inner(cmd, cwd, cols, rows, Some(env))
    }

    fn spawn_inner(
        cmd: &[String],
        cwd: &Path,
        cols: u16,
        rows: u16,
        env: Option<&[(String, String)]>,
    ) -> anyhow::Result<Self> {
        let (program, args) = cmd.split_first().ok_or_else(|| anyhow!("empty command"))?;
        // See `spawn_lock`: other children must not inherit this terminal's fds.
        let spawned = spawn_lock();
        let pair = native_pty_system()
            .openpty(size(cols, rows))
            .context("cannot open a pseudo-terminal")?;
        let mut builder = CommandBuilder::new(program);
        builder.args(args);
        builder.cwd(cwd);
        match env {
            Some(env) => {
                builder.env_clear();
                for (k, v) in env {
                    builder.env(k, v);
                }
            }
            None => builder.env("TERM", "xterm-256color"),
        }
        let child = pair
            .slave
            .spawn_command(builder)
            .with_context(|| format!("cannot start {program:?}"))?;
        // Close our copy of the slave so reads see EOF once the child's side closes.
        drop(pair.slave);
        drop(spawned);
        // Read now, while the child is certainly unreaped (its pid cannot be reused yet).
        let tree = child.process_id().map(ProcessTree::adopt);
        let reader = pair.master.try_clone_reader()?;
        let writer = pair.master.take_writer()?;
        Ok(PtySession {
            master: Mutex::new(pair.master),
            child: Mutex::new(child),
            tree,
            reader: Arc::new(Mutex::new(reader)),
            writer: Arc::new(Mutex::new(writer)),
        })
    }

    /// Input to the terminal. Every handle writes to the same terminal.
    pub fn writer(&self) -> Box<dyn Write + Send> {
        Box::new(SharedWriter(self.writer.clone()))
    }

    /// Output from the terminal. Every handle reads from the same stream.
    pub fn reader(&self) -> Box<dyn Read + Send> {
        Box::new(SharedReader(self.reader.clone()))
    }

    pub fn resize(&self, cols: u16, rows: u16) -> anyhow::Result<()> {
        lock(&self.master).resize(size(cols, rows))
    }

    /// Blocks until the child exits, reaping it; `None` if its status is unavailable.
    pub fn wait(&self) -> Option<u32> {
        loop {
            match self.try_wait(&mut lock(&self.child)) {
                Ok(Some(status)) => return Some(status.exit_code()),
                Ok(None) => {}
                Err(_) => return None,
            }
            std::thread::sleep(WAIT_POLL);
        }
    }

    /// Ends everything running on this terminal: the child and any background
    /// jobs it left behind. Sends SIGHUP, waits up to 300 ms, then SIGKILL
    /// (see `ProcessTree::end`), under the child's lock so `wait` cannot reap
    /// it meanwhile; then kills the child itself if it still runs. The
    /// terminal cannot be reassigned to another session while this one holds
    /// the master side. May reap the child; `wait` still reports its status
    /// afterwards. After a reap only the terminal's jobs are signalled, never
    /// the child's old group id.
    pub fn kill(&self) {
        let mut child = lock(&self.child);
        if let Some(tree) = &self.tree {
            tree.end(KILL_GRACE);
        }
        if let Ok(None) = self.try_wait(&mut child) {
            let _ = child.kill();
            let _ = self.try_wait(&mut child);
        }
    }

    /// The child's `try_wait`, which reaps it once it has exited. The tree
    /// is marked reaped as soon as an exit status is reported (later calls
    /// report the same, cached status) or the child can no longer be waited
    /// for, so `ProcessTree::end` never signals a group id that may have
    /// been reused. Every wait on the child goes through here.
    fn try_wait(
        &self,
        child: &mut Box<dyn Child + Send + Sync>,
    ) -> io::Result<Option<portable_pty::ExitStatus>> {
        let result = child.try_wait();
        if !matches!(result, Ok(None)) {
            if let Some(tree) = &self.tree {
                tree.mark_reaped();
            }
        }
        result
    }
}

impl Drop for PtySession {
    fn drop(&mut self) {
        self.kill();
        let _ = lock(&self.child).wait();
    }
}

fn size(cols: u16, rows: u16) -> PtySize {
    PtySize {
        rows,
        cols,
        pixel_width: 0,
        pixel_height: 0,
    }
}

fn lock<T: ?Sized>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

struct SharedReader(Arc<Mutex<Box<dyn Read + Send>>>);

impl Read for SharedReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        lock(&self.0).read(buf)
    }
}

struct SharedWriter(Arc<Mutex<Box<dyn Write + Send>>>);

impl Write for SharedWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        lock(&self.0).write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        lock(&self.0).flush()
    }
}
