#![cfg(feature = "local")]

//! `command` checks and `run_process`: the fail-line protocol, timeouts,
//! ending the whole tree, the output cap, the environment allowlist and
//! lost output. The child is `trainer-test-helper` (src/bin), so these run
//! on Windows too; only the tests that need POSIX behaviour (a job leaving
//! the process group with `setsid`, `sh` itself) are `cfg(unix)`.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};
use trainer::check::command::ProcessOutput;
use trainer::check::CheckOutcome;
use trainer::check::Criterion;
use trainer::check::{run_check, CheckContext, CheckSpec};

fn ctx(dir: &Path) -> CheckContext<'_> {
    CheckContext {
        module_dir: dir,
        lesson_dir: dir,
        work_dir: dir,
        answer: None,
        answers: None,
        nvim_lesson: false,
        exec: trainer::check::exec::default_exec(),
    }
}

/// The helper program, then `steps` (see src/bin/trainer-test-helper.rs).
fn helper(steps: &[&str]) -> Vec<String> {
    std::iter::once(env!("CARGO_BIN_EXE_trainer-test-helper").to_string())
        .chain(steps.iter().map(|s| s.to_string()))
        .collect()
}

fn cmd(steps: &[&str], timeout_secs: u64) -> CheckSpec {
    CheckSpec::Command {
        run: helper(steps),
        timeout_secs,
        env: Default::default(),
    }
}

fn run(steps: &[&str], timeout_secs: u64) -> CheckOutcome {
    let d = tempfile::tempdir().unwrap();
    run_check(&cmd(steps, timeout_secs), &ctx(d.path()))
}

fn process(steps: &[&str], timeout_secs: u64) -> ProcessOutput {
    let d = tempfile::tempdir().unwrap();
    trainer::check::command::run_process(&helper(steps), timeout_secs, &ctx(d.path())).unwrap()
}

/// The `NAME=VALUE` lines of the helper's `envdump`. Names are compared
/// ignoring case on Windows, as Windows does.
fn env_of(p: &ProcessOutput) -> BTreeMap<String, String> {
    p.stdout
        .lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| {
            let k = if cfg!(windows) {
                k.to_ascii_uppercase()
            } else {
                k.to_string()
            };
            (k, v.to_string())
        })
        .collect()
}

/// Whether `pid` ends within `within` (an orphan is reaped by the OS, which
/// can take a moment).
fn ends_within(pid: u32, within: Duration) -> bool {
    let deadline = Instant::now() + within;
    while trainer::platform::process::is_alive(pid) {
        if Instant::now() > deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

fn read_pid(path: &Path) -> u32 {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .trim()
        .parse()
        .unwrap()
}

#[test]
fn command_pass() {
    let o = run(&["out", "hello", "exit", "0"], 5);
    assert!(o.passed, "{:?}", o.failures);
    assert!(o.failures.is_empty());
}

#[test]
fn command_fail_lines() {
    let o = run(
        &[
            "out",
            r#"{"fail": "first problem"}"#,
            "out",
            "ignored",
            "out",
            r#"{"fail": "second"}"#,
        ],
        5,
    );
    assert!(!o.passed);
    assert_eq!(o.failures, vec!["first problem", "second"]);
}

#[test]
fn command_crash_message() {
    let o = run(
        &["err", "oops", "err", "boom here", "err", "", "exit", "3"],
        5,
    );
    assert!(!o.passed);
    assert_eq!(o.failures, vec!["the check script crashed: boom here"]);
}

#[test]
fn command_times_out() {
    let start = Instant::now();
    let o = run(&["sleep", "10000"], 1);
    assert!(
        start.elapsed() < Duration::from_secs(3),
        "{:?}",
        start.elapsed()
    );
    assert!(!o.passed);
    assert_eq!(
        o.failures,
        vec!["the check took longer than 1 s — is there an infinite loop?"]
    );
}

#[test]
fn command_output_capped() {
    let o = run(
        &[
            "bytes",
            "5242880",
            "a",
            "out",
            "",
            "out",
            r#"{"fail": "late"}"#,
        ],
        10,
    );
    // Output beyond 1 MiB is discarded, so the late fail line is not seen:
    // the check fails rather than pass on output it didn't see in full
    // (Plan 2c Task 4; it used to pass).
    assert!(!o.passed);
    assert_eq!(
        o.failures,
        ["the check script printed more than 1 MiB, so its output was cut short — does it print in a loop?"]
    );
}

#[test]
fn command_missing_program() {
    let d = tempfile::tempdir().unwrap();
    let spec = CheckSpec::Command {
        run: vec!["definitely-not-a-real-program".into()],
        timeout_secs: 5,
        env: Default::default(),
    };
    let o = run_check(&spec, &ctx(d.path()));
    assert_eq!(
        o.failures,
        vec!["couldn't run definitely-not-a-real-program — is it installed?"]
    );
}

#[test]
fn command_empty_run() {
    let d = tempfile::tempdir().unwrap();
    let spec = CheckSpec::Command {
        run: vec![],
        timeout_secs: 5,
        env: Default::default(),
    };
    let o = run_check(&spec, &ctx(d.path()));
    assert!(!o.passed);
    assert_eq!(o.failures.len(), 1);
}

#[test]
fn command_env_and_cwd() {
    // It runs in the working copy, with the three folders set.
    let d = tempfile::tempdir().unwrap();
    let p = trainer::check::command::run_process(
        &helper(&[
            "cwd",
            "env",
            "WORK_DIR",
            "env",
            "MODULE_DIR",
            "env",
            "LESSON_DIR",
        ]),
        5,
        &ctx(d.path()),
    )
    .unwrap();
    let lines: Vec<&str> = p.stdout.lines().collect();
    assert_eq!(lines.len(), 4, "{}", p.stdout);
    let real = |s: &str| std::fs::canonicalize(s).unwrap();
    let work = real(d.path().to_str().unwrap());
    assert_eq!(real(lines[0]), work, "the working folder");
    for (i, name) in [(1, "WORK_DIR"), (2, "MODULE_DIR"), (3, "LESSON_DIR")] {
        assert_eq!(real(lines[i]), work, "{name}");
    }
}

#[test]
fn criteria_partial_progress() {
    let d = tempfile::tempdir().unwrap();
    let item = |name: &str, steps: &[&str]| Criterion {
        name: name.into(),
        optional: false,
        check: cmd(steps, 5),
    };
    let spec = CheckSpec::Criteria {
        items: vec![
            item("one", &["exit", "0"]),
            item("two", &["out", r#"{"fail": "nope"}"#]),
            item("three", &["exit", "0"]),
        ],
    };
    let o = run_check(&spec, &ctx(d.path()));
    assert!(!o.passed);
    let results = o.criteria.unwrap();
    assert_eq!(results.len(), 3);
    assert_eq!(
        results.iter().map(|r| r.passed).collect::<Vec<_>>(),
        vec![true, false, true]
    );
    assert_eq!(o.failures, vec!["two: nope"]);
}

#[test]
fn process_reports_output_and_exit_code() {
    let p = process(&["out", "out", "err", "err", "exit", "3"], 5);
    assert_eq!(p.stdout, "out\n");
    assert_eq!(p.stderr, "err\n");
    assert_eq!(p.exit_code, Some(3));
    assert!(!p.timed_out);
    assert!(!p.truncated);
}

#[test]
fn process_reports_truncation() {
    let p = process(&["bytes", "2097152", "a"], 10);
    assert!(p.truncated);
    assert_eq!(p.stdout.len(), 1024 * 1024);
    assert_eq!(p.exit_code, Some(0));
}

#[test]
fn process_reports_timeout() {
    let p = process(&["sleep", "10000"], 1);
    assert!(p.timed_out);
    assert_eq!(p.exit_code, None);
}

#[test]
fn process_missing_program_is_an_error() {
    let d = tempfile::tempdir().unwrap();
    let cmd = vec!["definitely-not-a-real-program".to_string()];
    let e = trainer::check::command::run_process(&cmd, 5, &ctx(d.path())).unwrap_err();
    assert_eq!(
        e,
        "couldn't run definitely-not-a-real-program — is it installed?"
    );
}

/// A background job that leaves the check's process group with `setsid` and
/// keeps stdout and stderr open for 4 s, so ending the group can't close
/// them. The shell waits until it has left, so the group isn't ended first.
/// Dropping the guard ends it (its command line carries `tag`). Unix only:
/// a Windows job can't be left this way (a child stays in its Job Object).
#[cfg(unix)]
fn escapee(tag: &str) -> (String, Pkill) {
    let script = format!(
        "python3 -c 'import os,time; os.setsid(); open(\"left-{tag}\",\"w\").close(); time.sleep(4)' {tag} & \
         while [ ! -e left-{tag} ]; do sleep 0.02; done"
    );
    (script, Pkill(tag.to_string()))
}

/// Kills, on drop, every process whose command line contains the pattern.
#[cfg(unix)]
struct Pkill(String);
#[cfg(unix)]
impl Drop for Pkill {
    fn drop(&mut self) {
        let _ = std::process::Command::new("pkill")
            .args(["-f", &self.0])
            .status();
    }
}

/// `run_process` on a `/bin/sh` script, for the `setsid` tests.
#[cfg(unix)]
fn sh_process(script: &str, timeout_secs: u64) -> ProcessOutput {
    let d = tempfile::tempdir().unwrap();
    let cmd: Vec<String> = vec!["/bin/sh".into(), "-c".into(), script.into()];
    trainer::check::command::run_process(&cmd, timeout_secs, &ctx(d.path())).unwrap()
}

#[test]
#[cfg(unix)]
fn process_drain_grace_after_kill_is_shared_by_both_streams() {
    // Killed on timeout while an escaped job keeps both pipes open.
    let (job, _end) = escapee("r5-escapee-7131");
    let start = Instant::now();
    let p = sh_process(&format!("{job}; exec sleep 10"), 1);
    let took = start.elapsed();
    assert!(p.timed_out);
    assert!(p.output_lost, "{p:?}");
    // 1 s timeout plus one 500 ms grace in total (not one per stream).
    assert!(took < Duration::from_millis(1900), "{took:?}");
}

#[test]
fn timeout_ends_the_whole_tree() {
    // The background child and the foreground program are both ended, so
    // the pipes close at once: a timeout, but no lost output. (A process
    // group on Unix, a Job Object on Windows.)
    let pids = tempfile::tempdir().unwrap();
    let (bg, fg) = (pids.path().join("bg"), pids.path().join("fg"));
    let (bg_s, fg_s) = (bg.to_str().unwrap(), fg.to_str().unwrap());
    let start = Instant::now();
    let p = process(
        &[
            "spawn", "[", "pidfile", bg_s, "sleep", "600000", "]", "pidfile", fg_s, "sleep",
            "600000",
        ],
        1,
    );
    let took = start.elapsed();
    assert!(p.timed_out, "{p:?}");
    assert!(!p.output_lost, "{p:?}");
    assert!(took < Duration::from_millis(1600), "{took:?}");
    for (what, file) in [("background child", &bg), ("program", &fg)] {
        let pid = read_pid(file);
        assert!(
            ends_within(pid, Duration::from_secs(2)),
            "{what} {pid} still running"
        );
    }
}

#[test]
#[cfg(unix)]
fn setsid_escapee_reports_lost_output_in_bounded_time() {
    // Review Focus 4: a job that escapes the group with `setsid` holds the
    // pipes; the check fails loudly within its timeout plus the grace.
    let (job, _end) = escapee("r5-escapee-7132");
    let start = Instant::now();
    let p = sh_process(&format!("{job}; exit 0"), 1);
    let took = start.elapsed();
    assert!(p.output_lost, "{p:?}");
    assert!(!p.timed_out, "{p:?}");
    assert!(took < Duration::from_millis(1900), "{took:?}");
}

#[test]
fn process_waits_for_output_after_a_normal_exit() {
    // Output written just before a normal exit is always read in full.
    let p = process(&["lines", "2000", "line"], 10);
    assert_eq!(p.exit_code, Some(0));
    assert!(!p.output_lost);
    assert_eq!(p.stdout.lines().count(), 2000);
}

#[test]
#[cfg(unix)]
fn process_reports_lost_output_when_a_grandchild_holds_the_pipe() {
    // The child exits but an escaped job keeps stdout open past the
    // check's timeout: the output is reported lost, never as empty.
    let (job, _end) = escapee("r5-escapee-7133");
    let start = Instant::now();
    let p = sh_process(&format!("{job}; exit 0"), 1);
    assert!(p.output_lost, "{p:?}");
    assert!(!p.timed_out);
    assert!(start.elapsed() < Duration::from_millis(1900));
}

#[test]
#[cfg(unix)]
fn check_fails_when_its_output_cannot_be_read() {
    // Without the fix this passed: lost stdout looked like "no fail lines".
    let (job, _end) = escapee("r5-escapee-7134");
    let d = tempfile::tempdir().unwrap();
    let spec = CheckSpec::Command {
        run: vec![
            "/bin/sh".into(),
            "-c".into(),
            format!("{job}; echo '{{\"fail\": \"hidden\"}}'; exit 0"),
        ],
        timeout_secs: 1,
        env: Default::default(),
    };
    let o = run_check(&spec, &ctx(d.path()));
    assert!(!o.passed, "{o:?}");
    assert_eq!(
        o.failures,
        vec!["the check script's output couldn't be read"]
    );
}

#[test]
fn malformed_fail_line_fails_loudly() {
    let o = run(&["out", r#"{"fail": oops}"#, "exit", "0"], 5);
    assert!(!o.passed);
    assert_eq!(
        o.failures,
        vec!["the check script printed a malformed fail line: {\"fail\": oops}"]
    );
}

#[test]
fn fail_line_needs_a_string_message() {
    let o = run(&["out", r#"{"fail": 3}"#, "exit", "0"], 5);
    assert!(!o.passed, "{o:?}");
    assert!(o.failures[0].starts_with("the check script printed a malformed fail line:"));
}

#[test]
fn malformed_fail_line_is_truncated() {
    let line = format!("{{\"fail\": {}", "x".repeat(300));
    let o = run(&["out", &line], 5);
    assert!(!o.passed);
    assert!(o.failures[0].chars().count() < 200, "{}", o.failures[0]);
    assert!(o.failures[0].ends_with('…'), "{}", o.failures[0]);
}

#[test]
fn learner_style_brace_line_is_ignored() {
    let o = run(&["out", "{'a': 1}", "exit", "0"], 5);
    assert!(o.passed, "{o:?}");
}

#[test]
fn other_json_object_is_ignored() {
    let o = run(&["out", r#"{"a": 1}"#, "exit", "0"], 5);
    assert!(o.passed, "{o:?}");
}

#[test]
fn fail_line_with_extra_key_fails_loudly() {
    let o = run(&["out", r#"{"fail": "x", "extra": 1}"#, "exit", "0"], 5);
    assert!(!o.passed);
    assert_eq!(
        o.failures,
        vec!["the check script printed a malformed fail line: {\"fail\": \"x\", \"extra\": 1}"]
    );
}

#[test]
fn indented_fail_line_counts() {
    let o = run(&["out", r#"  {"fail": "indented"}"#, "exit", "0"], 5);
    assert_eq!(o.failures, vec!["indented"]);
}

#[test]
fn concurrent_processes_never_hold_each_others_pipes() {
    // Pipes are made close-on-exec only after creation on some platforms, so
    // a process spawned by another thread in that window inherits them and
    // keeps them open. Spawns are serialised so quick checks stay readable
    // while slow processes start alongside.
    let slow: Vec<_> = (0..32)
        .map(|_| std::thread::spawn(|| (0..3).for_each(|_| drop(process(&["sleep", "1500"], 5)))))
        .collect();
    let quick: Vec<_> = (0..8)
        .map(|_| {
            std::thread::spawn(|| {
                (0..60)
                    .map(|_| process(&["out", "hi"], 1))
                    .filter(|p| p.output_lost)
                    .count()
            })
        })
        .collect();
    let lost: usize = quick.into_iter().map(|t| t.join().unwrap()).sum();
    slow.into_iter().for_each(|t| t.join().unwrap());
    assert_eq!(lost, 0, "{lost} quick runs lost their output");
}

/// Checks and **Run** get an allowlisted environment, not the app's own: a
/// variable like PYTHONPATH (which shadows the standard library) or a token
/// never reaches a module's code. Runs itself again as a child process with
/// the leaking variables set, so this process's environment stays untouched.
#[test]
fn process_environment_is_allowlisted() {
    const CHILD: &str = "COURSE_ENV_TEST_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "process_environment_is_allowlisted",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .env("COURSE_TEST_SECRET", "1")
            .env("PYTHONPATH", "/nowhere")
            .env("CDPATH", "/tmp")
            .env("PS1", "$ ")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "child failed:\n{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        return;
    }
    let env = env_of(&process(&["envdump"], 5));
    for v in [
        "COURSE_TEST_SECRET",
        "PYTHONPATH",
        "CDPATH",
        "PS1",
        "COURSE_ENV_TEST_CHILD",
    ] {
        assert!(!env.contains_key(v), "{v} reached the check");
    }
    assert_eq!(env.get("TERM").map(String::as_str), Some("dumb"));
    assert_eq!(
        env.get("PATH"),
        Some(&std::env::var("PATH").unwrap()),
        "PATH is not the app PATH"
    );
    // What the OS needs is kept: HOME on Unix; SystemRoot and the like on
    // Windows (`platform::os_keeps_env`).
    let kept = if cfg!(windows) { "SYSTEMROOT" } else { "HOME" };
    assert!(
        env.get(kept).is_some_and(|v| !v.is_empty()),
        "{kept} was dropped"
    );
    for d in ["MODULE_DIR", "LESSON_DIR", "WORK_DIR"] {
        assert!(env.get(d).is_some_and(|v| !v.is_empty()), "{d} missing");
    }
}

// --- nvim_config = "lesson": the check's Neovim sandbox ------------------

fn nvim_ctx(dir: &Path, nvim_lesson: bool) -> CheckContext<'_> {
    CheckContext {
        nvim_lesson,
        exec: trainer::check::exec::default_exec(),
        ..ctx(dir)
    }
}

/// A lesson-mode check gets exactly the six sandbox variables, all inside
/// the working copy, so an `nvim` it runs loads the lesson's config and
/// never the learner's own.
#[test]
fn lesson_mode_check_runs_in_the_sandbox() {
    let d = tempfile::tempdir().unwrap();
    let w = d.path();
    let dump = |lesson: bool| {
        env_of(
            &trainer::check::command::run_process(&helper(&["envdump"]), 5, &nvim_ctx(w, lesson))
                .unwrap(),
        )
    };
    let env = dump(true);
    // The long form of the folder on Windows (`nvim::sandbox_root`), where
    // XDG_DATA_DIRS is also the working copy's data folder (`nvim::lesson_env`).
    let root = trainer::nvim::sandbox_root(w).unwrap();
    let at = |sub: &str| root.join(sub).to_string_lossy().into_owned();
    let data_dirs = if cfg!(windows) { "data" } else { ".xdg-none" };
    for (name, sub) in [
        ("XDG_CONFIG_HOME", "config"),
        ("XDG_DATA_HOME", "data"),
        ("XDG_STATE_HOME", "state"),
        ("XDG_CACHE_HOME", "cache"),
        ("XDG_CONFIG_DIRS", ".xdg-none"),
        ("XDG_DATA_DIRS", data_dirs),
    ] {
        assert_eq!(env.get(name), Some(&at(sub)), "{name}");
    }
    assert_eq!(
        env.keys().filter(|k| k.starts_with("XDG_")).count(),
        6,
        "other XDG variables: {env:?}"
    );
    // Outside lesson mode there are none, so this really tests something.
    assert!(!dump(false).keys().any(|k| k.starts_with("XDG_")));
}

/// Sets an environment variable of this test process until dropped.
struct EnvVar(&'static str);

impl EnvVar {
    fn set(name: &'static str, value: &str) -> Self {
        std::env::set_var(name, value);
        EnvVar(name)
    }
}

impl Drop for EnvVar {
    fn drop(&mut self) {
        std::env::remove_var(self.0);
    }
}

/// A clean-mode check (every check today) still sees no XDG_* at all: the
/// allowlist is unchanged.
#[test]
fn clean_mode_check_sees_no_xdg() {
    // Make sure the app has one to leak. std's environment lock only keeps
    // the set and other tests' reads from racing in memory; it doesn't hide
    // the variable from them. Every other test here runs its child through
    // the allowlist, which drops XDG_*, so none of them sees it, and the
    // guard removes it when this test ends, pass or fail.
    let _probe = EnvVar::set("XDG_TRAINER_PROBE", "leaked");
    let d = tempfile::tempdir().unwrap();
    let p =
        trainer::check::command::run_process(&helper(&["envdump"]), 5, &nvim_ctx(d.path(), false))
            .unwrap();
    let env = env_of(&p);
    assert!(
        !env.keys().any(|k| k.starts_with("XDG_")),
        "an XDG variable reached the check: {env:?}"
    );
}

/// Outside lesson mode, every check and Run gets `NVIM_LOG_FILE=/dev/null`
/// (`NUL` on Windows, `nvim::NO_LOG`):
/// its environment has no XDG_*, so a `nvim --clean` in it would open its
/// log under the learner's `~/.local/state`. A lesson-mode check's log goes
/// to the sandbox's `state/`, and the section 8.2 recipe sets the variable itself.
#[test]
fn clean_mode_check_turns_the_neovim_log_off() {
    let d = tempfile::tempdir().unwrap();
    let log = |lesson: bool| {
        trainer::check::command::run_process(
            &helper(&["env", "NVIM_LOG_FILE"]),
            5,
            &nvim_ctx(d.path(), lesson),
        )
        .unwrap()
        .stdout
    };
    let off = format!("{}\n", trainer::nvim::NO_LOG.1);
    assert_eq!(log(false), off);
    assert_ne!(log(true), off, "lesson mode keeps its own log setting");
}

/// A lesson-mode check passes only once its script says it finished, with
/// the done line `nvimcheck.lua`'s `done()` prints: Neovim exits 0 when the
/// learner's config quits it, before or during the check, and that must
/// never read as a pass.
#[test]
fn lesson_mode_check_needs_the_done_line() {
    let d = tempfile::tempdir().unwrap();
    let check =
        |steps: &[&str], lesson: bool| run_check(&cmd(steps, 5), &nvim_ctx(d.path(), lesson));
    let missing = check(&["out", "hello", "exit", "0"], true);
    assert!(!missing.passed);
    assert_eq!(
        missing.failures,
        vec!["the check didn't finish — does your init.lua quit or exit?"]
    );
    for done in [
        r#"{"done":true}"#,
        r#"{"done": true}"#,
        r#"  {"done": true}"#,
    ] {
        let o = check(&["out", "hello", "out", done], true);
        assert!(o.passed, "{done}: {:?}", o.failures);
    }
    // Not a done line: another value, or another key alongside.
    for not_done in [
        r#"{"done": false}"#,
        r#"{"done": true, "x": 1}"#,
        r#"{"done": "true"}"#,
    ] {
        let o = check(&["out", not_done], true);
        assert!(!o.passed, "{not_done}");
    }
    // Fail lines still win, and a crash is still a crash.
    let o = check(
        &[
            "out",
            r#"{"fail": "number is off"}"#,
            "out",
            r#"{"done": true}"#,
        ],
        true,
    );
    assert_eq!(o.failures, vec!["number is off"]);
    let o = check(&["err", "boom", "exit", "3"], true);
    assert_eq!(o.failures, vec!["the check script crashed: boom"]);
    // Every other check is unchanged: no done line needed.
    let o = check(&["out", "hello", "exit", "0"], false);
    assert!(o.passed, "{:?}", o.failures);
}

/// The recipe's `cquit 3` with nothing on stderr: the script ran to its end
/// without calling `done()`.
#[test]
fn lesson_mode_exit_3_without_output_names_done() {
    let d = tempfile::tempdir().unwrap();
    let o = run_check(&cmd(&["exit", "3"], 5), &nvim_ctx(d.path(), true));
    assert_eq!(
        o.failures,
        vec!["the check script crashed: it ended without calling done()"]
    );
    let o = run_check(&cmd(&["exit", "3"], 5), &nvim_ctx(d.path(), false));
    assert_eq!(
        o.failures,
        vec!["the check script crashed: no error output"]
    );
}

/// A Lua error ends stderr with its stack traceback; the crash message
/// quotes the error itself, the line before `stack traceback:`.
#[test]
fn a_lua_crash_names_the_error_not_the_traceback() {
    let o = run(
        &[
            "err",
            "E5113: Lua chunk: check.lua:2: attempt to index a nil value",
            "err",
            "stack traceback:",
            "err",
            "\tcheck.lua:2: in main chunk",
            "exit",
            "3",
        ],
        5,
    );
    assert_eq!(
        o.failures,
        vec![
            "the check script crashed: E5113: Lua chunk: check.lua:2: attempt to index a nil value"
        ]
    );
}

/// Plan 2c: a `python` check runs its script as the `sh -c "exec python3
/// \"$LESSON_DIR/…\""` command check did, with the same outcome on every
/// path of the fail-line protocol. Unix only: the native side is that `sh`
/// command (on Windows `sh` goes to WSL), and the working folder the two
/// sides print is compared as a POSIX path.
#[test]
#[cfg(unix)]
fn python_check_runs_like_command() {
    let tmp = tempfile::tempdir().unwrap();
    let module = tmp.path().join("mod");
    let lesson = module.join("01-ch/02-lesson");
    let lib = module.join("_lib");
    let work = tmp.path().join("work");
    for d in [&lesson, &lib, &work] {
        std::fs::create_dir_all(d).unwrap();
    }
    let scripts = [
        ("pass.py", "print('all good')\n"),
        ("fail.py", "print('{\"fail\": \"total should be 29 but is 30\"}')\n"),
        ("crash.py", "raise ValueError('boom')\n"),
        ("slow.py", "while True:\n    pass\n"),
        ("malformed.py", "print('{\"fail\": 3}')\n"),
        (
            "args.py",
            "import json, os, sys\nprint(json.dumps({'fail': ' '.join(sys.argv[1:]) + ' ' + os.getcwd()}))\n",
        ),
    ];
    for (name, text) in scripts {
        std::fs::write(lesson.join(name), text).unwrap();
    }
    std::fs::write(lib.join("shared.py"), scripts[1].1).unwrap();
    let ctx = CheckContext {
        module_dir: &module,
        lesson_dir: &lesson,
        work_dir: &work,
        answer: None,
        answers: None,
        nvim_lesson: false,
        exec: trainer::check::exec::default_exec(),
    };
    let both = |command: &str, script: &str, args: &[&str], timeout_secs: u64| {
        let cmd = CheckSpec::Command {
            run: vec!["sh".into(), "-c".into(), command.into()],
            timeout_secs,
            env: Default::default(),
        };
        let py = CheckSpec::Python {
            script: script.into(),
            args: args.iter().map(|a| a.to_string()).collect(),
            timeout_secs,
        };
        let (a, b) = (run_check(&cmd, &ctx), run_check(&py, &ctx));
        assert_eq!((a.passed, &a.failures), (b.passed, &b.failures), "{script}");
        b
    };
    assert!(both("exec python3 \"$LESSON_DIR/pass.py\"", "pass.py", &[], 15).passed);
    let o = both("exec python3 \"$LESSON_DIR/fail.py\"", "fail.py", &[], 15);
    assert_eq!(o.failures, ["total should be 29 but is 30"]);
    let o = both("exec python3 \"$LESSON_DIR/crash.py\"", "crash.py", &[], 15);
    assert_eq!(o.failures, ["the check script crashed: ValueError: boom"]);
    let o = both("exec python3 \"$LESSON_DIR/slow.py\"", "slow.py", &[], 1);
    assert_eq!(
        o.failures,
        ["the check took longer than 1 s — is there an infinite loop?"]
    );
    let o = both(
        "exec python3 \"$LESSON_DIR/malformed.py\"",
        "malformed.py",
        &[],
        15,
    );
    assert_eq!(
        o.failures,
        ["the check script printed a malformed fail line: {\"fail\": 3}"]
    );
    let o = both(
        "exec python3 \"$LESSON_DIR/args.py\" q1 receipt",
        "args.py",
        &["q1", "receipt"],
        15,
    );
    let cwd = std::fs::canonicalize(&work).unwrap();
    assert_eq!(o.failures, [format!("q1 receipt {}", cwd.display())]);
    // A shared helper, named as the case modules name casecheck.
    let o = both(
        "exec python3 \"$MODULE_DIR/_lib/shared.py\"",
        "../../_lib/shared.py",
        &[],
        15,
    );
    assert_eq!(o.failures, ["total should be 29 but is 30"]);
    // A script outside the module, or in its solutions, never runs.
    let refused = |script: &str| {
        run_check(
            &CheckSpec::Python {
                script: script.into(),
                args: vec![],
                timeout_secs: 15,
            },
            &ctx,
        )
        .failures
    };
    assert_eq!(
        refused("../../../outside.py"),
        ["../../../outside.py is outside the module folder"]
    );
    assert_eq!(
        refused("../../solutions/01-ch/02-lesson/x.py"),
        ["../../solutions/01-ch/02-lesson/x.py is in the module's solutions folder"]
    );
}

fn env_spec(run: &[&str], env: &[(&str, &str)]) -> CheckSpec {
    CheckSpec::Command {
        run: run.iter().map(|s| s.to_string()).collect(),
        timeout_secs: 5,
        env: env
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    }
}

#[test]
fn command_env_expands_lesson_dir_without_shell() {
    let d = tempfile::tempdir().unwrap();
    let mut run = helper(&["env", "NVIM_LOG_FILE"]);
    let spec = env_spec(&[], &[("NVIM_LOG_FILE", "$LESSON_DIR/log")]);
    let CheckSpec::Command { env, .. } = &spec else {
        unreachable!()
    };
    let p = trainer::check::command::run_process_env(&run, env, 5, &ctx(d.path())).unwrap();
    assert_eq!(p.stdout.trim_end(), format!("{}/log", d.path().display()));
    // Arguments expand too, in the middle of a string; other names stay.
    run = helper(&["print", "a=$WORK_DIR:$NOPE"]);
    let p = trainer::check::command::run_process_env(&run, &BTreeMap::new(), 5, &ctx(d.path()))
        .unwrap();
    assert_eq!(p.stdout, format!("a={}:$NOPE", d.path().display()));
}

#[test]
fn command_env_rejects_framework_keys() {
    for key in [
        "LESSON_DIR",
        "MODULE_DIR",
        "WORK_DIR",
        "PATH",
        "TERM",
        "HOME",
        "LC_ALL",
        "XDG_DATA_HOME",
        "XDG_CONFIG_DIRS",
        "WSLENV",
        "TEMP",
    ] {
        let problems = env_spec(&["true"], &[(key, "x")]).problems();
        assert_eq!(problems.len(), 1, "{key}: {problems:?}");
        assert!(problems[0].contains("set by the framework"), "{problems:?}");
    }
    for name in trainer::platform::WINDOWS_KEPT_ENV {
        let key = name.to_ascii_uppercase();
        if key
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        {
            let p = env_spec(&["true"], &[(key.as_str(), "x")]).problems();
            assert!(
                p.iter().any(|m| m.contains("set by the framework")),
                "{key}: {p:?}"
            );
        }
    }
    for key in ["lower", "1ST", "A-B", ""] {
        assert_eq!(
            env_spec(&["true"], &[(key, "x")]).problems().len(),
            1,
            "{key}"
        );
    }
    assert!(
        env_spec(&["true"], &[("NVIM_LOG_FILE", "x"), ("_OK1", "y")])
            .problems()
            .is_empty()
    );
}
