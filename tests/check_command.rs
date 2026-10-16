use std::path::Path;
use std::time::{Duration, Instant};
use trainer::check::{run_check, CheckContext, CheckOutcome, CheckSpec, Criterion};

fn ctx(dir: &Path) -> CheckContext<'_> {
    CheckContext {
        module_dir: dir,
        lesson_dir: dir,
        work_dir: dir,
        answer: None,
    }
}

fn sh(script: &str, timeout_secs: u64) -> CheckSpec {
    CheckSpec::Command {
        run: vec!["/bin/sh".into(), "-c".into(), script.into()],
        timeout_secs,
    }
}

fn run(script: &str, timeout_secs: u64) -> CheckOutcome {
    let d = tempfile::tempdir().unwrap();
    run_check(&sh(script, timeout_secs), &ctx(d.path()))
}

#[test]
fn command_pass() {
    let o = run("echo hello; echo '{\"note\": 1}' >/dev/null; exit 0", 5);
    assert!(o.passed, "{:?}", o.failures);
    assert!(o.failures.is_empty());
}

#[test]
fn command_fail_lines() {
    let o = run(
        "echo '{\"fail\": \"first problem\"}'; echo ignored; echo '{\"fail\": \"second\"}'",
        5,
    );
    assert!(!o.passed);
    assert_eq!(o.failures, vec!["first problem", "second"]);
}

#[test]
fn command_crash_message() {
    let o = run("echo oops >&2; echo 'boom here' >&2; echo >&2; exit 3", 5);
    assert!(!o.passed);
    assert_eq!(o.failures, vec!["the check script crashed: boom here"]);
}

#[test]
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
fn command_output_capped() {
    let o = run(
        "head -c 5242880 /dev/zero | tr '\\0' 'a'; echo; echo '{\"fail\": \"late\"}'",
        10,
    );
    // Output beyond 1 MiB is discarded, so the late fail line is not seen.
    assert!(o.passed, "{:?}", o.failures);
}

#[test]
fn command_missing_program() {
    let d = tempfile::tempdir().unwrap();
    let spec = CheckSpec::Command {
        run: vec!["definitely-not-a-real-program".into()],
        timeout_secs: 5,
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
    };
    let o = run_check(&spec, &ctx(d.path()));
    assert!(!o.passed);
    assert_eq!(o.failures.len(), 1);
}

#[test]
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
fn criteria_partial_progress() {
    let d = tempfile::tempdir().unwrap();
    let item = |name: &str, script: &str| Criterion {
        name: name.into(),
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
