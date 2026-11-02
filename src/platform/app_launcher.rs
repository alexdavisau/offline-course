//! The macOS app's entry point (`src/bin/offline-course.rs`): start the
//! local app in the background, wait a moment, and say why when it failed.
//!
//! It replaced `packaging/macos-launcher.sh` (Phase 12). A bundle whose main
//! executable is a script keeps its code signature in the script's extended
//! attributes, which copying can drop; macOS 27 then refuses every launch
//! ("spawn failed, error=162: Codesigning issue", measured 2026-11-02). A
//! Mach-O main executable carries its signature inside the file.

use std::fs::OpenOptions;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How a start went.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Still running after the wait, or finished with success (it found the
    /// app already running and opened the browser on it).
    Started,
    /// It finished with a failure; `reason` is the last line it logged.
    Failed { reason: String },
}

/// The reason when a failed start logged nothing.
pub const NO_REASON: &str = "it stopped without saying why";

/// Start `program` with `args` in its own process group, its output appended
/// to `log` and no input, then wait up to `wait` for it to finish. It keeps
/// running after this returns. Errors are the log or the program failing to
/// open or start.
pub fn launch(
    program: &Path,
    args: &[&str],
    log: &Path,
    wait: Duration,
) -> std::io::Result<Outcome> {
    if let Some(dir) = log.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let out = OpenOptions::new().create(true).append(true).open(log)?;
    let start = out.metadata()?.len();
    let err = out.try_clone()?;
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err);
    detach(&mut command);
    let mut child = command.spawn()?;
    let deadline = Instant::now() + wait;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(if status.success() {
                Outcome::Started
            } else {
                Outcome::Failed {
                    reason: last_line_since(log, start).unwrap_or_else(|| NO_REASON.to_string()),
                }
            });
        }
        if Instant::now() >= deadline {
            return Ok(Outcome::Started);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Its own process group, so it outlives the launcher and a signal to the
/// launcher's group doesn't reach it.
#[cfg(unix)]
fn detach(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}

#[cfg(not(unix))]
fn detach(_command: &mut Command) {}

/// The reason in what was written to `log` after byte `start`: the last
/// `error: ` line (an app already running may share the log and add its own
/// lines), else the last non-empty line; without the prefix. Reads at most
/// the last 64 KiB.
fn last_line_since(log: &Path, start: u64) -> Option<String> {
    let mut file = std::fs::File::open(log).ok()?;
    let len = file.metadata().ok()?.len();
    let from = start.max(len.saturating_sub(64 * 1024));
    file.seek(SeekFrom::Start(from)).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let mut lines = text.lines().rev().map(str::trim).filter(|l| !l.is_empty());
    if let Some(error) = lines.clone().find_map(|l| l.strip_prefix("error: ")) {
        return Some(error.to_string());
    }
    lines.next().map(str::to_string)
}

/// The alert's text for a failed start: the reason, then where the log is.
pub fn alert_message(reason: &str, log_shown_as: &str) -> String {
    format!("{reason}\n\nThe full log is in {log_shown_as}.")
}

/// Show an alert titled `title` (macOS: `osascript`, the text passed as
/// arguments so no quoting reaches AppleScript). Elsewhere, stderr.
pub fn alert(title: &str, message: &str) {
    #[cfg(target_os = "macos")]
    {
        let shown = Command::new("osascript")
            .args([
                "-e",
                "on run argv",
                "-e",
                "display alert (item 1 of argv) message (item 2 of argv) as critical",
                "-e",
                "end run",
                title,
                message,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if shown {
            return;
        }
    }
    eprintln!("{title}: {message}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_line_skips_blanks_and_the_error_prefix() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("t.log");
        std::fs::write(&log, "old run\nerror: old failure\n").unwrap();
        let start = std::fs::metadata(&log).unwrap().len();
        let mut text = std::fs::read_to_string(&log).unwrap();
        text.push_str("starting\nerror: cannot bind 127.0.0.1:4747: busy\n\n");
        std::fs::write(&log, text).unwrap();
        assert_eq!(
            last_line_since(&log, start).as_deref(),
            Some("cannot bind 127.0.0.1:4747: busy")
        );
    }

    #[test]
    fn the_error_line_wins_over_a_running_apps_later_line() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("t.log");
        let text = "error: cannot bind 127.0.0.1:4747: busy\nsynced 3 events\n";
        std::fs::write(&log, text).unwrap();
        assert_eq!(
            last_line_since(&log, 0).as_deref(),
            Some("cannot bind 127.0.0.1:4747: busy")
        );
        std::fs::write(&log, "stopped\n").unwrap();
        assert_eq!(last_line_since(&log, 0).as_deref(), Some("stopped"));
    }

    #[test]
    fn nothing_written_since_start_is_none() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("t.log");
        std::fs::write(&log, "error: an earlier run\n").unwrap();
        let start = std::fs::metadata(&log).unwrap().len();
        assert_eq!(last_line_since(&log, start), None);
    }

    #[test]
    fn alert_message_names_the_log() {
        assert_eq!(
            alert_message("port busy", "~/Library/Logs/Offline Course/trainer.log"),
            "port busy\n\nThe full log is in ~/Library/Logs/Offline Course/trainer.log."
        );
    }
}
