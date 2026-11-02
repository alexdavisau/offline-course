//! The macOS app's launcher core (`trainer::platform::app_launcher::launch`),
//! driven with the portable test helper standing in for `trainer`.

use std::path::Path;
use std::time::{Duration, Instant};

use trainer::platform::app_launcher::{launch, Outcome, NO_REASON};

fn helper() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_trainer-test-helper"))
}

#[test]
fn a_quick_failure_reports_its_last_logged_line() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("logs/trainer.log");
    let steps = [
        "out",
        "starting",
        "err",
        "error: cannot bind 127.0.0.1:4747: busy",
        "exit",
        "1",
    ];
    let outcome = launch(helper(), &steps, &log, Duration::from_secs(10)).unwrap();
    assert_eq!(
        outcome,
        Outcome::Failed {
            reason: "cannot bind 127.0.0.1:4747: busy".into()
        }
    );
}

#[test]
fn an_earlier_runs_error_is_not_this_runs_reason() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("trainer.log");
    std::fs::write(&log, "error: yesterday's failure\n").unwrap();
    let outcome = launch(helper(), &["exit", "1"], &log, Duration::from_secs(10)).unwrap();
    assert_eq!(
        outcome,
        Outcome::Failed {
            reason: NO_REASON.into()
        }
    );
}

#[test]
fn a_quick_success_is_started() {
    // The app was already running: trainer opens the browser on it and exits 0.
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("trainer.log");
    let steps = [
        "out",
        "Training is already running at http://127.0.0.1:4747/",
    ];
    let outcome = launch(helper(), &steps, &log, Duration::from_secs(10)).unwrap();
    assert_eq!(outcome, Outcome::Started);
}

#[test]
fn a_program_still_running_after_the_wait_is_started_and_keeps_running() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("trainer.log");
    let steps = ["sleep", "1500", "out", "still here"];
    let began = Instant::now();
    let outcome = launch(helper(), &steps, &log, Duration::from_millis(300)).unwrap();
    assert_eq!(outcome, Outcome::Started);
    assert!(
        began.elapsed() < Duration::from_millis(1400),
        "launch waited for the program"
    );
    let deadline = Instant::now() + Duration::from_secs(10);
    while !std::fs::read_to_string(&log)
        .unwrap_or_default()
        .contains("still here")
    {
        assert!(
            Instant::now() < deadline,
            "the program did not carry on after launch returned"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_missing_program_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("trainer.log");
    let missing = dir.path().join("no-such-trainer");
    assert!(launch(&missing, &[], &log, Duration::from_secs(1)).is_err());
}
