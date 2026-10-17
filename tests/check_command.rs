use std::path::Path;
use std::time::{Duration, Instant};
use trainer::check::{run_check, CheckContext, CheckOutcome, CheckSpec, Criterion};

fn ctx(dir: &Path) -> CheckContext<'_> {
    CheckContext {
        module_dir: dir,
        lesson_dir: dir,
        work_dir: dir,
        answer: None,
        answers: None,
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

fn process(script: &str, timeout_secs: u64) -> trainer::check::command::ProcessOutput {
    let d = tempfile::tempdir().unwrap();
    let cmd: Vec<String> = vec!["/bin/sh".into(), "-c".into(), script.into()];
    trainer::check::command::run_process(&cmd, timeout_secs, &ctx(d.path())).unwrap()
}

#[test]
fn process_reports_output_and_exit_code() {
    let p = process("echo out; echo err >&2; exit 3", 5);
    assert_eq!(p.stdout, "out\n");
    assert_eq!(p.stderr, "err\n");
    assert_eq!(p.exit_code, Some(3));
    assert!(!p.timed_out);
    assert!(!p.truncated);
}

#[test]
fn process_reports_truncation() {
    let p = process("head -c 2097152 /dev/zero | tr '\\0' 'a'", 10);
    assert!(p.truncated);
    assert_eq!(p.stdout.len(), 1024 * 1024);
    assert_eq!(p.exit_code, Some(0));
}

#[test]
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

#[test]
fn process_drain_grace_is_shared_by_both_streams() {
    // A background job keeps both pipes open after the child exits.
    let start = Instant::now();
    let p = process("sleep 5 & echo hi", 5);
    let took = start.elapsed();
    assert_eq!(p.exit_code, Some(0));
    // One 500 ms grace in total (not one per stream, ~1 s) plus slack.
    assert!(took < Duration::from_millis(900), "{took:?}");
}

#[test]
fn malformed_fail_line_fails_loudly() {
    let o = run("echo '{\"fail\": oops}'; exit 0", 5);
    assert!(!o.passed);
    assert_eq!(
        o.failures,
        vec!["the check script printed a malformed fail line: {\"fail\": oops}"]
    );
}

#[test]
fn fail_line_needs_a_string_message() {
    let o = run("echo '{\"fail\": 3}'; exit 0", 5);
    assert!(!o.passed, "{o:?}");
    assert!(o.failures[0].starts_with("the check script printed a malformed fail line:"));
}

#[test]
fn malformed_fail_line_is_truncated() {
    let long = "x".repeat(300);
    let o = run(&format!("echo '{{\"fail\": {long}'"), 5);
    assert!(!o.passed);
    assert!(o.failures[0].chars().count() < 200, "{}", o.failures[0]);
    assert!(o.failures[0].ends_with('…'), "{}", o.failures[0]);
}

#[test]
fn learner_style_brace_line_is_ignored() {
    let o = run("echo \"{'a': 1}\"; exit 0", 5);
    assert!(o.passed, "{o:?}");
}

#[test]
fn other_json_object_is_ignored() {
    let o = run("echo '{\"a\": 1}'; exit 0", 5);
    assert!(o.passed, "{o:?}");
}

#[test]
fn fail_line_with_extra_key_fails_loudly() {
    let o = run("echo '{\"fail\": \"x\", \"extra\": 1}'; exit 0", 5);
    assert!(!o.passed);
    assert_eq!(
        o.failures,
        vec!["the check script printed a malformed fail line: {\"fail\": \"x\", \"extra\": 1}"]
    );
}

#[test]
fn indented_fail_line_counts() {
    let o = run("echo '  {\"fail\": \"indented\"}'; exit 0", 5);
    assert_eq!(o.failures, vec!["indented"]);
}
