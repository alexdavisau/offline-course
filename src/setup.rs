//! A terminal lesson's setup (AUTHORING section 8.1.1) and a solution's
//! steps (section 9): programs run in a working copy, through the same
//! runner as a `command` check, so they get its environment allowlist, its
//! `$LESSON_DIR`, `$MODULE_DIR` and `$WORK_DIR` expansion, its process-group
//! clean-up and, on Windows, its routing of `sh` into WSL.
//!
//! Setup runs once in a fresh working copy, after the starters are copied:
//! in the local app just before the lesson's terminal first opens, and in
//! `validate`, preview and `trainer start` before anything else. Steps run
//! only in a scratch copy (`validate` and preview), after the solution's
//! overlay: they are the commands a learner would type.

use std::path::Path;

use crate::check::command::{run_process, ProcessOutput};
use crate::module::{Lesson, Module};
use crate::validate::with_context_exec;

/// How long a solution's or should-fail entry's steps may run, in seconds.
pub const STEPS_SECS: u64 = 20;

/// The failure's reason in plain words: the program's last line of error
/// output, the timeout, or why it couldn't start.
fn outcome(what: &str, secs: u64, out: Result<ProcessOutput, String>) -> Result<(), String> {
    let p = out?;
    if p.timed_out {
        return Err(format!("{what} took longer than {secs} s"));
    }
    if p.output_lost {
        return Err(format!("{what}'s output couldn't be read"));
    }
    if p.exit_code == Some(0) {
        return Ok(());
    }
    // stderr's last line, else stdout's: a script's progress goes to
    // stdout and its reason to stderr.
    let last_of = |t: &str| {
        t.lines()
            .map(str::trim)
            .rfind(|l| !l.is_empty())
            .map(str::to_string)
    };
    let last = last_of(&p.stderr)
        .or_else(|| last_of(&p.stdout))
        .unwrap_or_else(|| "no error output".to_string());
    let code = p.exit_code.map_or_else(
        || "it was stopped".to_string(),
        |c| format!("exit code {c}"),
    );
    Err(format!("{what} failed ({code}): {last}"))
}

/// Runs `argv` in `work` with the lesson's check context, natively (the
/// local app's executor), for at most `secs`.
fn run_in(
    m: &Module,
    l: &Lesson,
    work: &Path,
    argv: &[String],
    secs: u64,
) -> Result<ProcessOutput, String> {
    let exec = crate::check::exec::default_exec();
    with_context_exec(m, l, work, None, None, exec, |ctx| {
        run_process(argv, secs, ctx)
    })?
}

/// Runs the lesson's setup in `work`, which already holds a fresh copy of
/// its starters. `Ok` for a lesson without setup. The error is the reason,
/// for "This lesson's setup didn't work: <reason>".
pub fn run_setup(m: &Module, l: &Lesson, work: &Path) -> Result<(), String> {
    let Some(s) = &l.setup else {
        return Ok(());
    };
    outcome(
        "the setup",
        s.timeout_secs,
        run_in(m, l, work, &s.run, s.timeout_secs),
    )
}

/// Runs the shell commands `text` with `sh -c` in `work`: a solution's
/// or a should-fail entry's steps. The text goes as an argument, not a
/// file path, so it reaches `sh` inside WSL on Windows unchanged (as
/// `$LESSON_DIR`, `$MODULE_DIR` and `$WORK_DIR`, which are expanded).
pub fn run_steps(m: &Module, l: &Lesson, work: &Path, text: &str) -> Result<(), String> {
    let argv = vec!["sh".to_string(), "-c".to_string(), text.to_string()];
    outcome(
        "the steps",
        STEPS_SECS,
        run_in(m, l, work, &argv, STEPS_SECS),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out(code: Option<i32>, stderr: &str) -> Result<ProcessOutput, String> {
        Ok(ProcessOutput {
            stdout: String::new(),
            stderr: stderr.to_string(),
            exit_code: code,
            timed_out: false,
            truncated: false,
            output_lost: false,
        })
    }

    #[test]
    fn exit_zero_passes() {
        assert_eq!(outcome("the setup", 10, out(Some(0), "noise")), Ok(()));
    }

    #[test]
    fn a_failure_names_its_last_error_line() {
        let e = outcome(
            "the setup",
            10,
            out(Some(128), "one\nfatal: not a git repository\n\n"),
        )
        .unwrap_err();
        assert_eq!(
            e,
            "the setup failed (exit code 128): fatal: not a git repository"
        );
    }

    #[test]
    fn stderr_wins_over_stdout_progress() {
        let mut p = out(Some(1), "fatal: bad\n").unwrap();
        p.stdout = "step 1\nstep 2\n".into();
        assert_eq!(
            outcome("the setup", 10, Ok(p)).unwrap_err(),
            "the setup failed (exit code 1): fatal: bad"
        );
        let mut p = out(Some(1), "").unwrap();
        p.stdout = "only here\n".into();
        assert_eq!(
            outcome("the setup", 10, Ok(p)).unwrap_err(),
            "the setup failed (exit code 1): only here"
        );
    }

    #[test]
    fn a_timeout_says_so() {
        let mut p = out(None, "").unwrap();
        p.timed_out = true;
        assert_eq!(
            outcome("the setup", 7, Ok(p)).unwrap_err(),
            "the setup took longer than 7 s"
        );
    }

    #[test]
    fn a_program_that_wont_start_passes_its_reason_on() {
        assert_eq!(
            outcome(
                "the setup",
                10,
                Err("couldn't run git — is it installed?".into())
            )
            .unwrap_err(),
            "couldn't run git — is it installed?"
        );
    }
}
