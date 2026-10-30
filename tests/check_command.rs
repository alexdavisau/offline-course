#![cfg(feature = "local")]

use std::path::Path;
#[cfg(unix)]
use std::time::{Duration, Instant};
#[cfg(unix)]
use trainer::check::CheckOutcome;
#[cfg(unix)]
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

#[cfg(unix)]
fn sh(script: &str, timeout_secs: u64) -> CheckSpec {
    CheckSpec::Command {
        run: vec!["/bin/sh".into(), "-c".into(), script.into()],
        timeout_secs,
        env: Default::default(),
    }
}

#[cfg(unix)]
fn run(script: &str, timeout_secs: u64) -> CheckOutcome {
    let d = tempfile::tempdir().unwrap();
    run_check(&sh(script, timeout_secs), &ctx(d.path()))
}

#[test]
#[cfg(unix)]
fn command_pass() {
    let o = run("echo hello; echo '{\"note\": 1}' >/dev/null; exit 0", 5);
    assert!(o.passed, "{:?}", o.failures);
    assert!(o.failures.is_empty());
}

#[test]
#[cfg(unix)]
fn command_fail_lines() {
    let o = run(
        "echo '{\"fail\": \"first problem\"}'; echo ignored; echo '{\"fail\": \"second\"}'",
        5,
    );
    assert!(!o.passed);
    assert_eq!(o.failures, vec!["first problem", "second"]);
}

#[test]
#[cfg(unix)]
fn command_crash_message() {
    let o = run("echo oops >&2; echo 'boom here' >&2; echo >&2; exit 3", 5);
    assert!(!o.passed);
    assert_eq!(o.failures, vec!["the check script crashed: boom here"]);
}

#[test]
#[cfg(unix)]
fn command_times_out() {
    let start = Instant::now();
    let o = run("sleep 10; true", 1);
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
#[cfg(unix)]
fn command_output_capped() {
    let o = run(
        "head -c 5242880 /dev/zero | tr '\\0' 'a'; echo; echo '{\"fail\": \"late\"}'",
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
#[cfg(unix)]
fn command_env_and_cwd() {
    let d = tempfile::tempdir().unwrap();
    let o = run_check(
        &sh(
            "[ \"$(cd \"$WORK_DIR\" && pwd -P)\" = \"$(pwd -P)\" ] && [ -n \"$MODULE_DIR\" ] && [ -n \"$LESSON_DIR\" ] || echo '{\"fail\": \"env\"}'",
            5,
        ),
        &ctx(d.path()),
    );
    assert!(o.passed, "{:?}", o.failures);
}

#[test]
#[cfg(unix)]
fn criteria_partial_progress() {
    let d = tempfile::tempdir().unwrap();
    let item = |name: &str, script: &str| Criterion {
        name: name.into(),
        optional: false,
        check: sh(script, 5),
    };
    let spec = CheckSpec::Criteria {
        items: vec![
            item("one", "exit 0"),
            item("two", "echo '{\"fail\": \"nope\"}'"),
            item("three", "exit 0"),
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

#[cfg(unix)]
fn process(script: &str, timeout_secs: u64) -> trainer::check::command::ProcessOutput {
    let d = tempfile::tempdir().unwrap();
    let cmd: Vec<String> = vec!["/bin/sh".into(), "-c".into(), script.into()];
    trainer::check::command::run_process(&cmd, timeout_secs, &ctx(d.path())).unwrap()
}

#[test]
#[cfg(unix)]
fn process_reports_output_and_exit_code() {
    let p = process("echo out; echo err >&2; exit 3", 5);
    assert_eq!(p.stdout, "out\n");
    assert_eq!(p.stderr, "err\n");
    assert_eq!(p.exit_code, Some(3));
    assert!(!p.timed_out);
    assert!(!p.truncated);
}

#[test]
#[cfg(unix)]
fn process_reports_truncation() {
    let p = process("head -c 2097152 /dev/zero | tr '\\0' 'a'", 10);
    assert!(p.truncated);
    assert_eq!(p.stdout.len(), 1024 * 1024);
    assert_eq!(p.exit_code, Some(0));
}

#[test]
#[cfg(unix)]
fn process_reports_timeout() {
    let p = process("exec sleep 10", 1);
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
/// Dropping the guard ends it (its command line carries `tag`).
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

/// How many processes have `pattern` in their command line (pgrep run
/// directly, so no shell's command line matches).
#[cfg(unix)]
fn running(pattern: &str) -> usize {
    let o = std::process::Command::new("pgrep")
        .args(["-f", pattern])
        .output()
        .unwrap();
    String::from_utf8_lossy(&o.stdout).lines().count()
}

#[test]
#[cfg(unix)]
fn process_drain_grace_after_kill_is_shared_by_both_streams() {
    // Killed on timeout while an escaped job keeps both pipes open.
    let (job, _end) = escapee("r5-escapee-7131");
    let start = Instant::now();
    let p = process(&format!("{job}; exec sleep 10"), 1);
    let took = start.elapsed();
    assert!(p.timed_out);
    assert!(p.output_lost, "{p:?}");
    // 1 s timeout plus one 500 ms grace in total (not one per stream).
    assert!(took < Duration::from_millis(1900), "{took:?}");
}

#[test]
#[cfg(unix)]
fn timeout_ends_the_whole_group() {
    // The background job and the foreground child are both ended, so the
    // pipes close at once: a timeout, but no lost output.
    let _end = Pkill("sleep 712[12]".into());
    let start = Instant::now();
    let p = process("sleep 7121 & exec sleep 7122", 1);
    let took = start.elapsed();
    assert!(p.timed_out, "{p:?}");
    assert!(!p.output_lost, "{p:?}");
    assert!(took < Duration::from_millis(1600), "{took:?}");
    assert_eq!(running("sleep 7121"), 0);
    assert_eq!(running("sleep 7122"), 0);
}

#[test]
#[cfg(unix)]
fn setsid_escapee_reports_lost_output_in_bounded_time() {
    // Review Focus 4: a job that escapes the group with `setsid` holds the
    // pipes; the check fails loudly within its timeout plus the grace.
    let (job, _end) = escapee("r5-escapee-7132");
    let start = Instant::now();
    let p = process(&format!("{job}; exit 0"), 1);
    let took = start.elapsed();
    assert!(p.output_lost, "{p:?}");
    assert!(!p.timed_out, "{p:?}");
    assert!(took < Duration::from_millis(1900), "{took:?}");
}

#[test]
#[cfg(unix)]
fn process_waits_for_output_after_a_normal_exit() {
    // Output written just before a normal exit is always read in full.
    let p = process(
        "i=0; while [ $i -lt 2000 ]; do echo line$i; i=$((i+1)); done",
        10,
    );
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
    let p = process(&format!("{job}; exit 0"), 1);
    assert!(p.output_lost, "{p:?}");
    assert!(!p.timed_out);
    assert!(start.elapsed() < Duration::from_millis(1900));
}

#[test]
#[cfg(unix)]
fn check_fails_when_its_output_cannot_be_read() {
    // Without the fix this passed: lost stdout looked like "no fail lines".
    let (job, _end) = escapee("r5-escapee-7134");
    let o = run(
        &format!("{job}; echo '{{\"fail\": \"hidden\"}}'; exit 0"),
        1,
    );
    assert!(!o.passed, "{o:?}");
    assert_eq!(
        o.failures,
        vec!["the check script's output couldn't be read"]
    );
}

#[test]
#[cfg(unix)]
fn malformed_fail_line_fails_loudly() {
    let o = run("echo '{\"fail\": oops}'; exit 0", 5);
    assert!(!o.passed);
    assert_eq!(
        o.failures,
        vec!["the check script printed a malformed fail line: {\"fail\": oops}"]
    );
}

#[test]
#[cfg(unix)]
fn fail_line_needs_a_string_message() {
    let o = run("echo '{\"fail\": 3}'; exit 0", 5);
    assert!(!o.passed, "{o:?}");
    assert!(o.failures[0].starts_with("the check script printed a malformed fail line:"));
}

#[test]
#[cfg(unix)]
fn malformed_fail_line_is_truncated() {
    let long = "x".repeat(300);
    let o = run(&format!("echo '{{\"fail\": {long}'"), 5);
    assert!(!o.passed);
    assert!(o.failures[0].chars().count() < 200, "{}", o.failures[0]);
    assert!(o.failures[0].ends_with('…'), "{}", o.failures[0]);
}

#[test]
#[cfg(unix)]
fn learner_style_brace_line_is_ignored() {
    let o = run("echo \"{'a': 1}\"; exit 0", 5);
    assert!(o.passed, "{o:?}");
}

#[test]
#[cfg(unix)]
fn other_json_object_is_ignored() {
    let o = run("echo '{\"a\": 1}'; exit 0", 5);
    assert!(o.passed, "{o:?}");
}

#[test]
#[cfg(unix)]
fn fail_line_with_extra_key_fails_loudly() {
    let o = run("echo '{\"fail\": \"x\", \"extra\": 1}'; exit 0", 5);
    assert!(!o.passed);
    assert_eq!(
        o.failures,
        vec!["the check script printed a malformed fail line: {\"fail\": \"x\", \"extra\": 1}"]
    );
}

#[test]
#[cfg(unix)]
fn indented_fail_line_counts() {
    let o = run("echo '  {\"fail\": \"indented\"}'; exit 0", 5);
    assert_eq!(o.failures, vec!["indented"]);
}

#[test]
#[cfg(unix)]
fn concurrent_processes_never_hold_each_others_pipes() {
    // Pipes are made close-on-exec only after creation on some platforms, so
    // a process spawned by another thread in that window inherits them and
    // keeps them open. Spawns are serialised so quick checks stay readable
    // while slow processes start alongside.
    let slow: Vec<_> = (0..32)
        .map(|_| std::thread::spawn(|| (0..3).for_each(|_| drop(process("exec sleep 1.5", 5)))))
        .collect();
    let quick: Vec<_> = (0..8)
        .map(|_| {
            std::thread::spawn(|| {
                (0..60)
                    .map(|_| process("echo hi", 1))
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
#[cfg(unix)]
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
    let app_path = std::env::var("PATH").unwrap();
    // Looks in the exported environment, not at shell variables: dash (Linux
    // /bin/sh) sets PS1 itself even when the environment is empty.
    let script = r#"
        for v in COURSE_TEST_SECRET PYTHONPATH CDPATH PS1 COURSE_ENV_TEST_CHILD; do
            env | grep -q "^$v=" && echo "{\"fail\": \"$v reached the check\"}"
        done
        [ "$TERM" = dumb ] || echo '{"fail": "TERM is not dumb"}'
        [ "$PATH" = "$WANT_PATH" ] || echo '{"fail": "PATH is not the app PATH"}'
        [ -n "$HOME" ] || echo '{"fail": "HOME was dropped"}'
        [ -n "$MODULE_DIR" ] && [ -n "$LESSON_DIR" ] && [ -n "$WORK_DIR" ] || echo '{"fail": "dirs missing"}'
        exit 0
    "#;
    // WANT_PATH can't be passed through the environment (it would be dropped),
    // so it is written into the script.
    let script = format!("WANT_PATH='{app_path}'\n{script}");
    let o = run(&script, 5);
    assert!(o.passed, "{:?}", o.failures);
}

// --- nvim_config = "lesson": the check's Neovim sandbox ------------------

#[cfg(unix)]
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
#[cfg(unix)]
fn lesson_mode_check_runs_in_the_sandbox() {
    let d = tempfile::tempdir().unwrap();
    let script = r#"
w="$WORK_DIR"
test "$XDG_CONFIG_HOME" = "$w/config" || echo '{"fail": "XDG_CONFIG_HOME"}'
test "$XDG_DATA_HOME" = "$w/data" || echo '{"fail": "XDG_DATA_HOME"}'
test "$XDG_STATE_HOME" = "$w/state" || echo '{"fail": "XDG_STATE_HOME"}'
test "$XDG_CACHE_HOME" = "$w/cache" || echo '{"fail": "XDG_CACHE_HOME"}'
test "$XDG_CONFIG_DIRS" = "$w/.xdg-none" || echo '{"fail": "XDG_CONFIG_DIRS"}'
test "$XDG_DATA_DIRS" = "$w/.xdg-none" || echo '{"fail": "XDG_DATA_DIRS"}'
test "$(env | grep -c '^XDG_')" = 6 || echo '{"fail": "other XDG variables"}'
echo '{"done": true}'
"#;
    let o = run_check(&sh(script, 5), &nvim_ctx(d.path(), true));
    assert!(o.passed, "{:?}", o.failures);
    // The same script fails outside lesson mode, so it really tests something.
    let o = run_check(&sh(script, 5), &nvim_ctx(d.path(), false));
    assert!(!o.passed);
}

/// Sets an environment variable of this test process until dropped.
#[cfg(unix)]
struct EnvVar(&'static str);

#[cfg(unix)]
impl EnvVar {
    fn set(name: &'static str, value: &str) -> Self {
        std::env::set_var(name, value);
        EnvVar(name)
    }
}

#[cfg(unix)]
impl Drop for EnvVar {
    fn drop(&mut self) {
        std::env::remove_var(self.0);
    }
}

/// A clean-mode check (every check today) still sees no XDG_* at all: the
/// allowlist is unchanged.
#[test]
#[cfg(unix)]
fn clean_mode_check_sees_no_xdg() {
    // Make sure the app has one to leak. std's environment lock only keeps
    // the set and other tests' reads from racing in memory; it doesn't hide
    // the variable from them. Every other test here runs its child through
    // the allowlist, which drops XDG_*, so none of them sees it, and the
    // guard removes it when this test ends, pass or fail.
    let _probe = EnvVar::set("XDG_TRAINER_PROBE", "leaked");
    let d = tempfile::tempdir().unwrap();
    let script =
        r#"env | grep -q '^XDG_' && echo '{"fail": "an XDG variable reached the check"}'; exit 0"#;
    let o = run_check(&sh(script, 5), &nvim_ctx(d.path(), false));
    assert!(o.passed, "{:?}", o.failures);
}

/// Outside lesson mode, every check and Run gets `NVIM_LOG_FILE=/dev/null`:
/// its environment has no XDG_*, so a `nvim --clean` in it would open its
/// log under the learner's `~/.local/state`. A lesson-mode check's log goes
/// to the sandbox's `state/`, and the §8.2 recipe sets the variable itself.
#[test]
#[cfg(unix)]
fn clean_mode_check_turns_the_neovim_log_off() {
    let d = tempfile::tempdir().unwrap();
    let script = r#"test "$NVIM_LOG_FILE" = /dev/null || echo '{"fail": "NVIM_LOG_FILE"}'; echo '{"done": true}'"#;
    let o = run_check(&sh(script, 5), &nvim_ctx(d.path(), false));
    assert!(o.passed, "{:?}", o.failures);
    let o = run_check(&sh(script, 5), &nvim_ctx(d.path(), true));
    assert!(!o.passed, "lesson mode keeps its own log setting");
}

/// A lesson-mode check passes only once its script says it finished, with
/// the done line `nvimcheck.lua`'s `done()` prints: Neovim exits 0 when the
/// learner's config quits it, before or during the check, and that must
/// never read as a pass.
#[test]
#[cfg(unix)]
fn lesson_mode_check_needs_the_done_line() {
    let d = tempfile::tempdir().unwrap();
    let missing = run_check(&sh("echo hello; exit 0", 5), &nvim_ctx(d.path(), true));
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
        let script = format!("echo hello; echo '{done}'");
        let o = run_check(&sh(&script, 5), &nvim_ctx(d.path(), true));
        assert!(o.passed, "{done}: {:?}", o.failures);
    }
    // Not a done line: another value, or another key alongside.
    for not_done in [
        r#"{"done": false}"#,
        r#"{"done": true, "x": 1}"#,
        r#"{"done": "true"}"#,
    ] {
        let script = format!("echo '{not_done}'");
        let o = run_check(&sh(&script, 5), &nvim_ctx(d.path(), true));
        assert!(!o.passed, "{not_done}");
    }
    // Fail lines still win, and a crash is still a crash.
    let o = run_check(
        &sh(
            r#"echo '{"fail": "number is off"}'; echo '{"done": true}'"#,
            5,
        ),
        &nvim_ctx(d.path(), true),
    );
    assert_eq!(o.failures, vec!["number is off"]);
    let o = run_check(&sh("echo boom >&2; exit 3", 5), &nvim_ctx(d.path(), true));
    assert_eq!(o.failures, vec!["the check script crashed: boom"]);
    // Every other check is unchanged: no done line needed.
    let o = run_check(&sh("echo hello; exit 0", 5), &nvim_ctx(d.path(), false));
    assert!(o.passed, "{:?}", o.failures);
}

/// The recipe's `cquit 3` with nothing on stderr: the script ran to its end
/// without calling `done()`.
#[test]
#[cfg(unix)]
fn lesson_mode_exit_3_without_output_names_done() {
    let d = tempfile::tempdir().unwrap();
    let o = run_check(&sh("exit 3", 5), &nvim_ctx(d.path(), true));
    assert_eq!(
        o.failures,
        vec!["the check script crashed: it ended without calling done()"]
    );
    let o = run_check(&sh("exit 3", 5), &nvim_ctx(d.path(), false));
    assert_eq!(
        o.failures,
        vec!["the check script crashed: no error output"]
    );
}

/// A Lua error ends stderr with its stack traceback; the crash message
/// quotes the error itself, the line before `stack traceback:`.
#[test]
#[cfg(unix)]
fn a_lua_crash_names_the_error_not_the_traceback() {
    let script = r#"printf 'E5113: Lua chunk: check.lua:2: attempt to index a nil value\nstack traceback:\n\tcheck.lua:2: in main chunk\n' >&2; exit 3"#;
    let o = run(script, 5);
    assert_eq!(
        o.failures,
        vec![
            "the check script crashed: E5113: Lua chunk: check.lua:2: attempt to index a nil value"
        ]
    );
}

/// Plan 2c: a `python` check runs its script as the `sh -c "exec python3
/// \"$LESSON_DIR/…\""` command check did, with the same outcome on every
/// path of the fail-line protocol.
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
    let spec = env_spec(
        &["printenv", "NVIM_LOG_FILE"],
        &[("NVIM_LOG_FILE", "$LESSON_DIR/log")],
    );
    let CheckSpec::Command { run, env, .. } = &spec else {
        unreachable!()
    };
    let p = trainer::check::command::run_process_env(run, env, 5, &ctx(d.path())).unwrap();
    assert_eq!(p.stdout.trim_end(), format!("{}/log", d.path().display()));
    // Arguments expand too, in the middle of a string; other names stay.
    let spec = env_spec(&["printf", "%s", "a=$WORK_DIR:$NOPE"], &[]);
    let CheckSpec::Command { run, env, .. } = &spec else {
        unreachable!()
    };
    let p = trainer::check::command::run_process_env(run, env, 5, &ctx(d.path())).unwrap();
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
