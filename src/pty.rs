//! Pseudo-terminal sessions. All OS-specific process and terminal code lives here.

use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{anyhow, Context};
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};

/// How often `wait` polls for exit. Polling (rather than a blocking wait that
/// holds the child) keeps `kill` usable from another thread at any time.
const WAIT_POLL: Duration = Duration::from_millis(20);

/// How long `kill` waits after SIGHUP before sending SIGKILL.
const KILL_GRACE: Duration = Duration::from_millis(300);

/// Which shell a terminal lesson runs. Lessons get a fixed course shell, never
/// the learner's own `$SHELL` with its startup files, so prompts, aliases (an
/// `ls` that adds icons) and key bindings are the same for everyone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellKind {
    Zsh,
    Bash,
    Sh,
}

/// The course shell: its program, arguments and kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CourseShell {
    pub kind: ShellKind,
    pub program: String,
    pub args: Vec<String>,
}

impl CourseShell {
    /// Program then arguments, as `PtySession::spawn_clean` takes them.
    pub fn command(&self) -> Vec<String> {
        std::iter::once(self.program.clone())
            .chain(self.args.iter().cloned())
            .collect()
    }

    /// The prompt: the working folder's name then `$ ` (sh can only show `$ `).
    pub fn prompt(&self) -> &'static str {
        match self.kind {
            ShellKind::Zsh => "%1~ $ ",
            ShellKind::Bash => "\\W $ ",
            ShellKind::Sh => "$ ",
        }
    }
}

/// `/bin/zsh -f` on macOS (no startup files at all); elsewhere `bash
/// --noprofile --norc` when bash is installed, else `/bin/sh` (which reads only
/// `$ENV`, and that is never passed on).
pub fn course_shell() -> CourseShell {
    let shell = |kind, program: &str, args: &[&str]| CourseShell {
        kind,
        program: program.to_string(),
        args: args.iter().map(|a| a.to_string()).collect(),
    };
    if cfg!(target_os = "macos") && Path::new("/bin/zsh").is_file() {
        return shell(ShellKind::Zsh, "/bin/zsh", &["-f"]);
    }
    match find_program("bash") {
        Some(bash) => shell(ShellKind::Bash, &bash, &["--noprofile", "--norc"]),
        None => shell(ShellKind::Sh, "/bin/sh", &[]),
    }
}

/// The first executable `name` on the course PATH (see `clean_env`).
fn find_program(name: &str) -> Option<String> {
    find_in(&course_path(), name)
}

/// The first file `name` in the absolute folders of `path`. A relative entry
/// would resolve against the server's own working folder, so it is skipped.
fn find_in(path: &str, name: &str) -> Option<String> {
    path.split(':')
        .filter(|d| Path::new(d).is_absolute())
        .map(|d| Path::new(d).join(name))
        .find(|p| p.is_file())
        .map(|p| p.to_string_lossy().into_owned())
}

/// Searched first, so the course's tools come from the usual places; the
/// app's own PATH follows, so NixOS and Guix systems still find theirs.
const MIN_PATH: &str = "/usr/local/bin:/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin:/sbin";

/// The minimal list, then the app's PATH without its relative entries (`.`
/// or `bin` would resolve against whatever folder the shell is in).
fn course_path() -> String {
    path_from(&std::env::var("PATH").unwrap_or_default())
}

fn path_from(app: &str) -> String {
    std::iter::once(MIN_PATH)
        .chain(app.split(':').filter(|d| Path::new(d).is_absolute()))
        .collect::<Vec<_>>()
        .join(":")
}

/// The variables a lesson's processes keep from the app's environment: HOME,
/// USER, LOGNAME, LANG, LC_* and TMPDIR, plus any starting with one of
/// `keep_prefixes`. Everything else is dropped. Shared by `clean_env` (the
/// terminal and Neovim) and `run_process` (checks and **Run**).
pub fn allowlisted(keep_prefixes: &[&str]) -> Vec<(String, String)> {
    std::env::vars()
        .filter(|(k, _)| {
            matches!(k.as_str(), "HOME" | "USER" | "LOGNAME" | "LANG" | "TMPDIR")
                || k.starts_with("LC_")
                || keep_prefixes.iter().any(|p| k.starts_with(p))
        })
        .collect()
}

/// The environment for a lesson's terminal or Neovim, built from an allowlist
/// rather than inherited (see `allowlisted`): EDITOR and VISUAL, which put zsh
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
    /// The slave's name, for finding background jobs on this terminal.
    tty: Option<String>,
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
        let spawned = crate::check::command::spawn_lock();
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
        let tty = child.process_id().and_then(tty_of);
        let reader = pair.master.try_clone_reader()?;
        let writer = pair.master.take_writer()?;
        Ok(PtySession {
            master: Mutex::new(pair.master),
            child: Mutex::new(child),
            tty,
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
            match lock(&self.child).try_wait() {
                Ok(Some(status)) => return Some(status.exit_code()),
                Ok(None) => {}
                Err(_) => return None,
            }
            std::thread::sleep(WAIT_POLL);
        }
    }

    /// Ends everything running on this terminal: the child and any background
    /// jobs it left behind. Sends SIGHUP, waits up to 300 ms, then SIGKILL.
    ///
    /// Jobs are the processes whose controlling terminal is this one, listed
    /// once up front: when the child (the session leader) exits, the terminal
    /// is revoked and they can no longer be found that way. The terminal
    /// cannot be reassigned while this session holds the master side.
    /// The child's process group (its pid: portable-pty makes it a session
    /// leader) is signalled only while the child is unreaped, checked under
    /// the same lock, and a job is only re-signalled while it is seen alive,
    /// so a reused pid is not hit. May reap the child; `wait` still reports
    /// its status afterwards.
    pub fn kill(&self) {
        let mut child = lock(&self.child);
        let own = child.process_id().map(|p| p.to_string());
        let mut jobs = self.tty.as_deref().map(on_terminal).unwrap_or_default();
        jobs.retain(|p| Some(p) != own.as_ref());
        for signal in ["-HUP", "-KILL"] {
            if let (Ok(None), Some(pid)) = (child.try_wait(), &own) {
                quiet("/bin/kill", &[signal, "--", &format!("-{pid}")]);
            }
            jobs.retain(|p| alive(p));
            if !jobs.is_empty() {
                let pids: Vec<&str> = jobs.iter().map(String::as_str).collect();
                quiet("/bin/kill", &[&[signal, "--"][..], &pids].concat());
            }
            let deadline = Instant::now() + KILL_GRACE;
            loop {
                let reaped = !matches!(child.try_wait(), Ok(None));
                jobs.retain(|p| alive(p));
                if reaped && jobs.is_empty() {
                    return;
                }
                if Instant::now() >= deadline {
                    break;
                }
                std::thread::sleep(WAIT_POLL);
            }
        }
    }
}

impl Drop for PtySession {
    fn drop(&mut self) {
        self.kill();
        let _ = lock(&self.child).wait();
    }
}

/// Runs a signalling helper, ignoring its output; true if it exited 0.
/// "No such process" is an expected outcome, not an error.
fn quiet(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn alive(pid: &str) -> bool {
    quiet("/bin/kill", &["-0", pid])
}

/// Runs `/bin/ps` with `args`. Its stdout pipe is created under the spawn
/// lock (see `spawn_lock`), which is released before the output is read.
fn ps(args: &[&str]) -> Option<std::process::Output> {
    let child = {
        let _spawned = crate::check::command::spawn_lock();
        Command::new("/bin/ps")
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?
    };
    child.wait_with_output().ok()
}

/// Pids of the processes whose controlling terminal is `tty`. (`ps` rather
/// than `pgrep -t`, which matches nothing on current macOS.)
fn on_terminal(tty: &str) -> Vec<String> {
    let Some(out) = ps(&["-ax", "-o", "pid=,tty="]) else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| {
            let mut cols = line.split_whitespace();
            let (pid, t) = (cols.next()?, cols.next()?);
            (t == tty).then(|| pid.to_string())
        })
        .collect()
}

/// The name of `pid`'s controlling terminal as `ps` gives it (e.g. `ttys012`).
fn tty_of(pid: u32) -> Option<String> {
    let out = ps(&["-o", "tty=", "-p", &pid.to_string()])?;
    let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let valid = name.starts_with("tty") && name.bytes().all(|b| b.is_ascii_alphanumeric());
    valid.then_some(name)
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

#[cfg(test)]
mod tests {
    use super::{find_in, path_from, MIN_PATH};

    #[test]
    fn relative_path_entries_are_dropped() {
        assert_eq!(path_from(""), MIN_PATH);
        assert_eq!(
            path_from("bin:.::/opt/tools/bin:./x"),
            format!("{MIN_PATH}:/opt/tools/bin")
        );
    }

    #[test]
    fn programs_are_only_found_in_absolute_folders() {
        // Tests run in the crate root, which holds Cargo.toml.
        assert_eq!(find_in(".:", "Cargo.toml"), None);
        let root = env!("CARGO_MANIFEST_DIR");
        assert_eq!(
            find_in(&format!(".:{root}"), "Cargo.toml"),
            Some(format!("{root}/Cargo.toml"))
        );
    }
}
