//! Pseudo-terminal sessions. All OS-specific process and terminal code lives here.

use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{anyhow, Context};
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};

/// How often `wait` polls for exit. Polling (rather than a blocking wait that
/// holds the child) keeps `kill` usable from another thread at any time.
const WAIT_POLL: Duration = Duration::from_millis(20);

/// The learner's shell for `terminal` lessons: `$SHELL`, else `/bin/zsh`.
pub fn default_shell() -> String {
    std::env::var("SHELL")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "/bin/zsh".to_string())
}

/// A child process attached to a pseudo-terminal. Shareable across threads:
/// one thread may block in `wait` while another calls `kill` or `resize`.
/// Dropping a session whose child is still running kills and reaps it.
pub struct PtySession {
    master: Mutex<Box<dyn MasterPty + Send>>,
    child: Mutex<Box<dyn Child + Send + Sync>>,
    reader: Arc<Mutex<Box<dyn Read + Send>>>,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
}

impl PtySession {
    /// Spawns `cmd` (program then arguments) in `cwd` on a new `cols`×`rows` terminal.
    pub fn spawn(cmd: &[String], cwd: &Path, cols: u16, rows: u16) -> anyhow::Result<Self> {
        let (program, args) = cmd.split_first().ok_or_else(|| anyhow!("empty command"))?;
        let pair = native_pty_system()
            .openpty(size(cols, rows))
            .context("cannot open a pseudo-terminal")?;
        let mut builder = CommandBuilder::new(program);
        builder.args(args);
        builder.cwd(cwd);
        builder.env("TERM", "xterm-256color");
        let child = pair
            .slave
            .spawn_command(builder)
            .with_context(|| format!("cannot start {program:?}"))?;
        // Close our copy of the slave so reads see EOF once the child's side closes.
        drop(pair.slave);
        let reader = pair.master.try_clone_reader()?;
        let writer = pair.master.take_writer()?;
        Ok(PtySession {
            master: Mutex::new(pair.master),
            child: Mutex::new(child),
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

    /// Hangs up on the child, then force-kills it after a short grace period.
    /// Does not reap: follow with `wait`. Errors if the child already exited.
    pub fn kill(&self) -> io::Result<()> {
        lock(&self.child).kill()
    }
}

impl Drop for PtySession {
    fn drop(&mut self) {
        let child = self.child.get_mut().unwrap_or_else(|e| e.into_inner());
        if let Ok(None) = child.try_wait() {
            let _ = child.kill();
            let _ = child.wait();
        }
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
