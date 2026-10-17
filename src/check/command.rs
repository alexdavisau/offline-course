use super::{CheckContext, CheckOutcome};
use serde::Serialize;
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

const OUTPUT_CAP: usize = 1024 * 1024;
const POLL: Duration = Duration::from_millis(50);
/// How long, in total across both pipes, to wait for them to close after the
/// child has exited or been killed. A grandchild can hold the pipe open; we then stop waiting rather
/// than hang, and use whatever was read up to that point.
const READER_GRACE: Duration = Duration::from_millis(500);

/// Reads a pipe to EOF on a thread, keeping at most `OUTPUT_CAP` bytes and
/// discarding the rest (it must keep draining so the child never blocks).
/// The buffer, and whether anything was discarded, is sent once the pipe closes.
fn spawn_reader<R: Read + Send + 'static>(mut pipe: R) -> Receiver<(Vec<u8>, bool)> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut kept = Vec::new();
        let mut truncated = false;
        let mut chunk = [0u8; 8192];
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let room = OUTPUT_CAP.saturating_sub(kept.len());
                    truncated |= n > room;
                    kept.extend_from_slice(&chunk[..n.min(room)]);
                }
            }
        }
        let _ = tx.send((kept, truncated));
    });
    rx
}

/// Waits for a reader until the shared `deadline`, so a pipe held open by a
/// grandchild costs at most one grace period across both streams.
fn collect(rx: Receiver<(Vec<u8>, bool)>, deadline: Instant) -> (String, bool) {
    let left = deadline.saturating_duration_since(Instant::now());
    let (bytes, truncated) = rx.recv_timeout(left).unwrap_or_default();
    (String::from_utf8_lossy(&bytes).into_owned(), truncated)
}

fn fail(msg: impl Into<String>) -> CheckOutcome {
    CheckOutcome::from_failures(vec![msg.into()])
}

/// What a finished (or stopped) process left behind. Each stream keeps at
/// most 1 MiB; `truncated` says whether either lost anything.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProcessOutput {
    pub stdout: String,
    pub stderr: String,
    /// `None` when the process was killed (timeout or signal).
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub truncated: bool,
}

/// Runs `cmd` in the working copy with `MODULE_DIR`, `LESSON_DIR` and
/// `WORK_DIR` set, killing it after `timeout_secs`. Shared by the `command`
/// check and the lesson Run button. The error is a learner-readable reason.
pub fn run_process(
    cmd: &[String],
    timeout_secs: u64,
    ctx: &CheckContext,
) -> Result<ProcessOutput, String> {
    let Some(program) = cmd.first() else {
        return Err("there is no command to run".to_string());
    };
    let not_installed = || format!("couldn't run {program} — is it installed?");
    let mut child = Command::new(program)
        .args(&cmd[1..])
        .current_dir(ctx.work_dir)
        .env("MODULE_DIR", ctx.module_dir)
        .env("LESSON_DIR", ctx.lesson_dir)
        .env("WORK_DIR", ctx.work_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| not_installed())?;
    let stdout_rx = child.stdout.take().map(spawn_reader);
    let stderr_rx = child.stderr.take().map(spawn_reader);

    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            Ok(None) => thread::sleep(POLL),
            Err(_) => return Err(not_installed()),
        }
    };

    let drain = Instant::now() + READER_GRACE;
    let (stdout, out_cut) = stdout_rx.map(|rx| collect(rx, drain)).unwrap_or_default();
    let (stderr, err_cut) = stderr_rx.map(|rx| collect(rx, drain)).unwrap_or_default();
    Ok(ProcessOutput {
        stdout,
        stderr,
        exit_code: status.and_then(|s| s.code()),
        timed_out: status.is_none(),
        truncated: out_cut || err_cut,
    })
}

/// How many characters of a malformed fail line the failure quotes.
const MALFORMED_SHOWN: usize = 120;

/// The message of a `{"fail": "<string>"}` line, or `None` if it isn't one.
fn fail_message(line: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(line.trim_end()).ok()?;
    let obj = v.as_object()?;
    (obj.len() == 1)
        .then(|| obj.get("fail")?.as_str().map(str::to_string))
        .flatten()
}

fn truncate(s: &str, max: usize) -> String {
    let s = s.trim_end();
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max).collect();
        t.push('…');
        t
    }
}

pub fn run_command(run: &[String], timeout_secs: u64, ctx: &CheckContext) -> CheckOutcome {
    if run.is_empty() {
        return fail("this lesson's check has no command to run");
    }
    let p = match run_process(run, timeout_secs, ctx) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    if p.timed_out {
        return fail(format!(
            "the check took longer than {timeout_secs} s — is there an infinite loop?"
        ));
    }
    let (stdout, stderr) = (p.stdout, p.stderr);

    // A line starting `{"fail"` must be exactly `{"fail": "<string>"}`: a
    // broken one is reported, never skipped, so it can't make a check pass.
    // Every other line (learner output such as `{'a': 1}`) is ignored.
    let failures: Vec<String> = stdout
        .lines()
        .map(str::trim_start)
        .filter(|l| l.starts_with("{\"fail\""))
        .map(|l| match fail_message(l) {
            Some(m) => m,
            None => format!(
                "the check script printed a malformed fail line: {}",
                truncate(l, MALFORMED_SHOWN)
            ),
        })
        .collect();
    if !failures.is_empty() {
        return CheckOutcome::from_failures(failures);
    }
    if p.exit_code != Some(0) {
        let last = stderr
            .lines()
            .map(str::trim)
            .rfind(|l| !l.is_empty())
            .unwrap_or("no error output");
        return fail(format!("the check script crashed: {last}"));
    }
    CheckOutcome::from_failures(vec![])
}
