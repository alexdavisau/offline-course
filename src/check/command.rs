use super::{CheckContext, CheckOutcome};
use serde::{Deserialize, Serialize};
#[cfg(feature = "local")]
use {
    crate::process::{allowlisted, spawn_lock},
    std::io::Read,
    std::process::{Command, Stdio},
    std::sync::mpsc::{self, Receiver},
    std::thread,
    std::time::{Duration, Instant},
};

/// How much of each output stream a check or Run keeps.
pub const OUTPUT_CAP: usize = 1024 * 1024;
// Spawning children is the `local` build's job; the server build has none of it.
#[cfg(feature = "local")]
const POLL: Duration = Duration::from_millis(50);
/// How long, in total across both pipes, to wait for them to close after the
/// child was killed on timeout. A grandchild can hold the pipe open; we then
/// stop waiting rather than hang, and report the output as lost.
#[cfg(feature = "local")]
const READER_GRACE: Duration = Duration::from_millis(500);

/// What a reader thread hands back once its pipe closes (or fails).
#[cfg(feature = "local")]
struct Drained {
    kept: Vec<u8>,
    truncated: bool,
    failed: bool,
}

/// Reads a pipe to EOF on a thread, keeping at most `OUTPUT_CAP` bytes and
/// discarding the rest (it must keep draining so the child never blocks).
/// The buffer, and whether anything was discarded, is sent once the pipe closes.
#[cfg(feature = "local")]
fn spawn_reader<R: Read + Send + 'static>(mut pipe: R) -> Receiver<Drained> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut kept = Vec::new();
        let mut truncated = false;
        let mut failed = false;
        let mut chunk = [0u8; 8192];
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    let room = OUTPUT_CAP.saturating_sub(kept.len());
                    truncated |= n > room;
                    kept.extend_from_slice(&chunk[..n.min(room)]);
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => {
                    failed = true;
                    break;
                }
            }
        }
        let _ = tx.send(Drained {
            kept,
            truncated,
            failed,
        });
    });
    rx
}

/// Waits for a reader until the shared `deadline`. Returns the text, whether
/// it was truncated, and whether it was lost (the reader timed out or failed),
/// so lost output is never mistaken for empty output.
#[cfg(feature = "local")]
fn collect(rx: Receiver<Drained>, deadline: Instant) -> (String, bool, bool) {
    let left = deadline.saturating_duration_since(Instant::now());
    match rx.recv_timeout(left) {
        Ok(d) => (
            String::from_utf8_lossy(&d.kept).into_owned(),
            d.truncated,
            d.failed,
        ),
        Err(_) => (String::new(), false, true),
    }
}

fn fail(msg: impl Into<String>) -> CheckOutcome {
    CheckOutcome::from_failures(vec![msg.into()])
}

/// What a finished (or stopped) process left behind. Each stream keeps at
/// most 1 MiB; `truncated` says whether either lost anything.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessOutput {
    pub stdout: String,
    pub stderr: String,
    /// `None` when the process was killed (timeout or signal).
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub truncated: bool,
    /// A pipe couldn't be read to the end (a reader failed, or a grandchild
    /// held it open past the deadline). The streams may be incomplete.
    pub output_lost: bool,
}

/// Runs `cmd` in the working copy, killing it after `timeout_secs`. The child
/// gets an allowlisted environment (see `crate::process::allowlisted`), not the
/// app's own: the app's PATH unchanged (no minimal list in front, which on
/// macOS would put the Xcode `python3` stub ahead of the learner's Python),
/// `TERM=dumb`, and `MODULE_DIR`, `LESSON_DIR` and `WORK_DIR`; in a
/// `nvim_config = "lesson"` lesson, also the Neovim sandbox's six XDG
/// variables (`crate::nvim::lesson_env`), and otherwise
/// `NVIM_LOG_FILE=/dev/null` (`crate::nvim::NO_LOG`). So PYTHONPATH,
/// CDPATH and the app's tokens never reach a module's code. Shared by the `command`
/// check and the lesson Run button. The error is a learner-readable reason.
/// A build without the `local` feature never runs anything, nor does an
/// executor other than the local app's ([`super::exec::Exec::runs_host_programs`], so
/// never the server's): they refuse with "Do this in the local app".
pub fn run_process(
    cmd: &[String],
    timeout_secs: u64,
    ctx: &CheckContext,
) -> Result<ProcessOutput, String> {
    #[cfg(not(feature = "local"))]
    {
        let _ = (cmd, timeout_secs, ctx);
        Err(crate::process::LOCAL_ONLY.to_string())
    }
    #[cfg(feature = "local")]
    {
        if !ctx.exec.runs_host_programs() {
            return Err(crate::process::LOCAL_ONLY.to_string());
        }
        spawn_and_wait(cmd, timeout_secs, ctx)
    }
}

#[cfg(feature = "local")]
fn spawn_and_wait(
    cmd: &[String],
    timeout_secs: u64,
    ctx: &CheckContext,
) -> Result<ProcessOutput, String> {
    let Some(program) = cmd.first() else {
        return Err("there is no command to run".to_string());
    };
    let not_installed = || format!("couldn't run {program} — is it installed?");
    let spawned = spawn_lock();
    let mut command = Command::new(program);
    command
        .env_clear()
        .envs(allowlisted(&[]))
        .env("TERM", "dumb");
    if let Some(path) = std::env::var_os("PATH") {
        command.env("PATH", path);
    }
    if ctx.nvim_lesson {
        let sandbox = crate::nvim::lesson_env(ctx.work_dir)
            .map_err(|e| format!("couldn't set up Neovim's folders: {e}"))?;
        command.envs(sandbox);
    } else {
        // A clean-mode Neovim (`nvim --clean -l main.lua`) has no XDG_* here,
        // so it would open its log under the learner's HOME.
        let (var, value) = crate::nvim::NO_LOG;
        command.env(var, value);
    }
    let mut child = command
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
    drop(spawned);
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

    // A child that exited on its own gets the rest of its timeout for the
    // readers to reach EOF (never less than the grace); a killed one only the
    // short grace. Either way the wait is bounded, and a miss is reported.
    let grace_end = Instant::now() + READER_GRACE;
    let drain = match status {
        Some(_) => deadline.max(grace_end),
        None => grace_end,
    };
    let (stdout, out_cut, out_lost) = stdout_rx.map(|rx| collect(rx, drain)).unwrap_or_default();
    let (stderr, err_cut, err_lost) = stderr_rx.map(|rx| collect(rx, drain)).unwrap_or_default();
    Ok(ProcessOutput {
        stdout,
        stderr,
        exit_code: status.and_then(|s| s.code()),
        timed_out: status.is_none(),
        truncated: out_cut || err_cut,
        output_lost: out_lost || err_lost,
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
    match run_process(run, timeout_secs, ctx) {
        Ok(p) => interpret(&p, timeout_secs, ctx),
        Err(e) => fail(e),
    }
}

/// A `python` check: `script` (relative to the lesson folder, inside the
/// module and outside `solutions/`) runs through `ctx.exec` with `args`, and
/// its output is read by the same fail-line protocol as a `command` check.
pub fn run_python(
    script: &str,
    args: &[String],
    timeout_secs: u64,
    ctx: &CheckContext,
) -> CheckOutcome {
    let path = match super::module_path(ctx.module_dir, ctx.lesson_dir, script) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    let secs = ctx.exec.check_secs(timeout_secs);
    match ctx.exec.python(ctx, &path, args, secs) {
        Ok(p) => interpret(&p, secs, ctx),
        Err(e) => fail(e),
    }
}

/// What a check that ran out of time says: its own `timeout_secs`, or a
/// goals check's whole budget ([`super::CHECK_BUDGET`]).
pub fn timeout_message(secs: u64) -> String {
    format!("the check took longer than {secs} s — is there an infinite loop?")
}

/// Reads a check script's output (the fail-line protocol, AUTHORING §5.5).
/// Shared by every executor, so the local app and the server read a
/// script's output the same way.
pub fn interpret(p: &ProcessOutput, timeout_secs: u64, ctx: &CheckContext) -> CheckOutcome {
    if p.timed_out {
        return fail(timeout_message(timeout_secs));
    }
    if p.output_lost {
        return fail("the check script's output couldn't be read");
    }
    // A fail line may be in what was dropped: a check passes only on output
    // it saw in full.
    if p.truncated {
        return fail(format!(
            "the check script printed more than {} MiB, so its output was cut short — does it print in a loop?",
            OUTPUT_CAP / (1024 * 1024)
        ));
    }
    let (stdout, stderr) = (&p.stdout, &p.stderr);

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
        if ctx.nvim_lesson && p.exit_code == Some(3) && stderr.trim().is_empty() {
            // The recipe's `cquit 3`, reached with nothing reported.
            return fail("the check script crashed: it ended without calling done()");
        }
        return fail(format!("the check script crashed: {}", crash_line(stderr)));
    }
    // Neovim exits 0 when the learner's config quits it, before or during
    // the check, so a lesson-mode check passes only once its script said it
    // finished (AUTHORING §8.2).
    if ctx.nvim_lesson && !stdout.lines().any(is_done_line) {
        return fail(DIDNT_FINISH);
    }
    CheckOutcome::from_failures(vec![])
}

/// A lesson-mode check that never printed the done line.
pub const DIDNT_FINISH: &str = "the check didn't finish — does your init.lua quit or exit?";

/// Whether `line` is exactly `{"done": true}`, which `nvimcheck.lua`'s
/// `done()` prints last (spacing free, no other keys).
fn is_done_line(line: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(line.trim())
        .is_ok_and(|v| v == serde_json::json!({ "done": true }))
}

/// The line of a crash's stderr that says what went wrong: the last one, or
/// for a Lua error, the last one before its `stack traceback:`.
fn crash_line(stderr: &str) -> &str {
    let lines: Vec<&str> = stderr.lines().map(str::trim).collect();
    let end = lines
        .iter()
        .rposition(|l| *l == "stack traceback:")
        .unwrap_or(lines.len());
    let last = |n: usize| lines[..n].iter().rfind(|l| !l.is_empty()).copied();
    last(end)
        .or_else(|| last(lines.len()))
        .unwrap_or("no error output")
}
