use super::{CheckContext, CheckOutcome};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[cfg(feature = "local")]
use {
    crate::platform::process::ProcessTree,
    crate::process::{allowlisted, spawn_lock},
    std::io::{self, Read},
    std::process::{Child, Command, ExitStatus, Stdio},
    std::sync::mpsc::{self, Receiver},
    std::thread::{self, JoinHandle},
    std::time::{Duration, Instant},
};

/// How much of each output stream a check or Run keeps.
pub const OUTPUT_CAP: usize = 1024 * 1024;
// Spawning children is the `local` build's job; the server build has none of it.
#[cfg(feature = "local")]
const POLL: Duration = Duration::from_millis(50);
/// How long, in total across both pipes, to wait for them to close after the
/// child was killed on timeout. On Unix the child's whole process group is
/// ended, so only a job that left the group (`setsid`) can still hold a pipe
/// open; elsewhere any grandchild can. We then stop waiting rather than hang,
/// and report the output as lost.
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
fn spawn_reader<R: Read + Send + 'static>(
    name: &str,
    mut pipe: R,
) -> io::Result<(Receiver<Drained>, JoinHandle<()>)> {
    let (tx, rx) = mpsc::channel();
    let handle = thread::Builder::new().name(name.into()).spawn(move || {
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
    })?;
    Ok((rx, handle))
}

/// Waits for a reader until the shared `deadline`. Returns the text, whether
/// it was truncated, and whether it was lost (the reader timed out or failed),
/// so lost output is never mistaken for empty output. The thread is joined
/// only once it has sent, so the join is immediate; one still blocked (a
/// `setsid` job holds its pipe) is left to end when that pipe closes.
#[cfg(feature = "local")]
fn collect(
    (rx, handle): (Receiver<Drained>, JoinHandle<()>),
    deadline: Instant,
) -> (String, bool, bool) {
    let left = deadline.saturating_duration_since(Instant::now());
    match rx.recv_timeout(left) {
        Ok(d) => {
            let _ = handle.join();
            (
                String::from_utf8_lossy(&d.kept).into_owned(),
                d.truncated,
                d.failed,
            )
        }
        Err(_) => (String::new(), false, true),
    }
}

/// Ends the child's whole tree (on Unix its process group: its background
/// jobs, and a foreground grandchild that would outlive a killed shell),
/// then the child itself, and reaps it. The tree is ended while the leader
/// is still unreaped, so its id can't have been reused. Called on timeout
/// and after a normal exit alike: a check's leftover job is ended quietly,
/// SIGHUP then SIGKILL at once (zero grace).
#[cfg(feature = "local")]
fn end_and_reap(child: &mut Child, tree: &ProcessTree) -> io::Result<ExitStatus> {
    tree.end(Duration::ZERO);
    let _ = child.kill();
    let status = child.wait();
    tree.mark_reaped();
    status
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
    /// A pipe couldn't be read to the end (a reader failed, or a descendant
    /// held it open past the deadline: on Unix only one that left the
    /// process group with `setsid`). The streams may be incomplete.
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
    run_process_env(cmd, &BTreeMap::new(), timeout_secs, ctx)
}

/// [`run_process`] with a `command` check's `env` table: its values (and
/// every argument) have `$LESSON_DIR`, `$MODULE_DIR` and `$WORK_DIR`
/// expanded, nothing else, and no shell is involved. The program is then
/// mapped for the OS (`crate::platform::resolve_program`).
pub fn run_process_env(
    cmd: &[String],
    env: &BTreeMap<String, String>,
    timeout_secs: u64,
    ctx: &CheckContext,
) -> Result<ProcessOutput, String> {
    #[cfg(not(feature = "local"))]
    {
        let _ = (cmd, env, timeout_secs, ctx);
        Err(crate::process::LOCAL_ONLY.to_string())
    }
    #[cfg(feature = "local")]
    {
        if !ctx.exec.runs_host_programs() {
            return Err(crate::process::LOCAL_ONLY.to_string());
        }
        spawn_and_wait(cmd, env, timeout_secs, ctx)
    }
}

#[cfg(feature = "local")]
fn spawn_and_wait(
    cmd: &[String],
    env: &BTreeMap<String, String>,
    timeout_secs: u64,
    ctx: &CheckContext,
) -> Result<ProcessOutput, String> {
    let expanded: Vec<String> = cmd.iter().map(|a| expand_vars(a, ctx)).collect();
    let cmd = crate::platform::resolve_program(&expanded);
    let Some(program) = cmd.first() else {
        return Err("there is no command to run".to_string());
    };
    let not_installed = || format!("couldn't run {program} — is it installed?");
    // Once it has started, a failure to wait for it isn't a missing program.
    let lost_track = || format!("couldn't wait for {program} to finish");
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
    // After the defaults, so a check may move `NVIM_LOG_FILE`; before the
    // three folders, which no `env` key may name (validated).
    for (key, value) in env {
        command.env(key, expand_vars(value, ctx));
    }
    command
        .args(&cmd[1..])
        .current_dir(ctx.work_dir)
        .env("MODULE_DIR", ctx.module_dir)
        .env("LESSON_DIR", ctx.lesson_dir)
        .env("WORK_DIR", ctx.work_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // A tree of its own, so the check's descendants can be ended together
    // (`end_and_reap`).
    let (mut child, tree) = ProcessTree::spawn(&mut command).map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            not_installed()
        } else {
            format!("couldn't start {program}")
        }
    })?;
    drop(spawned);
    let readers = (|| {
        let out = child.stdout.take().map(|p| spawn_reader("check-stdout", p));
        let err = child.stderr.take().map(|p| spawn_reader("check-stderr", p));
        Ok::<_, io::Error>((out.transpose()?, err.transpose()?))
    })();
    let (stdout_rx, stderr_rx) = match readers {
        Ok(r) => r,
        Err(_) => {
            let _ = end_and_reap(&mut child, &tree);
            return Err("couldn't read the program's output".to_string());
        }
    };

    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    let status = loop {
        match tree.has_exited(&mut child) {
            Ok(true) => match end_and_reap(&mut child, &tree) {
                Ok(status) => break Some(status),
                Err(_) => return Err(lost_track()),
            },
            Ok(false) if Instant::now() >= deadline => {
                let _ = end_and_reap(&mut child, &tree);
                break None;
            }
            Ok(false) => thread::sleep(POLL),
            Err(_) => {
                let _ = end_and_reap(&mut child, &tree);
                return Err(lost_track());
            }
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

/// `s` with `$LESSON_DIR`, `$MODULE_DIR` and `$WORK_DIR` replaced by the
/// context's folders. A `$NAME` is the longest run of letters, digits and
/// underscores, so `$LESSON_DIRS` is another variable; any other name, and
/// a lone `$`, stays as written.
#[cfg(feature = "local")]
fn expand_vars(s: &str, ctx: &CheckContext) -> String {
    expand_with(s, &|name| match name {
        "LESSON_DIR" => Some(ctx.lesson_dir.to_string_lossy().into_owned()),
        "MODULE_DIR" => Some(ctx.module_dir.to_string_lossy().into_owned()),
        "WORK_DIR" => Some(ctx.work_dir.to_string_lossy().into_owned()),
        _ => None,
    })
}

#[cfg(feature = "local")]
fn expand_with(s: &str, value: &dyn Fn(&str) -> Option<String>) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find('$') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let len = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(after.len());
        match value(&after[..len]) {
            Some(v) if len > 0 => out.push_str(&v),
            _ => out.push_str(&rest[at..at + 1 + len]),
        }
        rest = &after[len..];
    }
    out.push_str(rest);
    out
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

pub fn run_command(
    run: &[String],
    env: &BTreeMap<String, String>,
    timeout_secs: u64,
    ctx: &CheckContext,
) -> CheckOutcome {
    if run.is_empty() {
        return fail("this lesson's check has no command to run");
    }
    match run_process_env(run, env, timeout_secs, ctx) {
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

#[cfg(all(test, feature = "local"))]
mod tests {
    use super::expand_with;

    fn lookup(name: &str) -> Option<String> {
        (name == "LESSON_DIR").then(|| "/l d".to_string())
    }

    #[test]
    fn only_the_named_variables_expand_anywhere_in_a_string() {
        assert_eq!(
            expand_with("luafile $LESSON_DIR/check.lua", &lookup),
            "luafile /l d/check.lua"
        );
        assert_eq!(
            expand_with("a=$LESSON_DIR:$LESSON_DIR", &lookup),
            "a=/l d:/l d"
        );
        assert_eq!(
            expand_with("$OTHER $LESSON_DIRS $ $", &lookup),
            "$OTHER $LESSON_DIRS $ $"
        );
        assert_eq!(expand_with("cost$", &lookup), "cost$");
        assert_eq!(expand_with("é$LESSON_DIR€", &lookup), "é/l d€");
    }
}
