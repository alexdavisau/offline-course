use super::{CheckContext, CheckOutcome};
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

const OUTPUT_CAP: usize = 1024 * 1024;
const POLL: Duration = Duration::from_millis(50);
/// How long to wait for a pipe to close after the child has exited or been
/// killed. A grandchild can hold the pipe open; we then stop waiting rather
/// than hang, and use whatever was read up to that point.
const READER_GRACE: Duration = Duration::from_millis(500);

/// Reads a pipe to EOF on a thread, keeping at most `OUTPUT_CAP` bytes and
/// discarding the rest (it must keep draining so the child never blocks).
/// The buffer is sent through the channel once the pipe closes.
fn spawn_reader<R: Read + Send + 'static>(mut pipe: R) -> Receiver<Vec<u8>> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut kept = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let room = OUTPUT_CAP.saturating_sub(kept.len());
                    kept.extend_from_slice(&chunk[..n.min(room)]);
                }
            }
        }
        let _ = tx.send(kept);
    });
    rx
}

fn collect(rx: Receiver<Vec<u8>>) -> String {
    let bytes = rx.recv_timeout(READER_GRACE).unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn fail(msg: impl Into<String>) -> CheckOutcome {
    CheckOutcome::from_failures(vec![msg.into()])
}

pub fn run_command(run: &[String], timeout_secs: u64, ctx: &CheckContext) -> CheckOutcome {
    let Some(program) = run.first() else {
        return fail("this lesson's check has no command to run");
    };
    let mut child = match Command::new(program)
        .args(&run[1..])
        .current_dir(ctx.work_dir)
        .env("MODULE_DIR", ctx.module_dir)
        .env("LESSON_DIR", ctx.lesson_dir)
        .env("WORK_DIR", ctx.work_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(_) => return fail(format!("couldn't run {program} — is it installed?")),
    };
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
            Err(_) => return fail(format!("couldn't run {program} — is it installed?")),
        }
    };
    let Some(status) = status else {
        return fail(format!(
            "the check took longer than {timeout_secs} s — is there an infinite loop?"
        ));
    };

    let stdout = stdout_rx.map(collect).unwrap_or_default();
    let stderr = stderr_rx.map(collect).unwrap_or_default();

    let failures: Vec<String> = stdout
        .lines()
        .filter(|l| l.starts_with('{'))
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| v.get("fail")?.as_str().map(str::to_string))
        .collect();
    if !failures.is_empty() {
        return CheckOutcome::from_failures(failures);
    }
    if !status.success() {
        let last = stderr
            .lines()
            .map(str::trim)
            .rfind(|l| !l.is_empty())
            .unwrap_or("no error output");
        return fail(format!("the check script crashed: {last}"));
    }
    CheckOutcome::from_failures(vec![])
}
