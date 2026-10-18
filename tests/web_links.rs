//! Runs the lesson-link tests in `tests/js/` with Node's built-in test runner.
//! Node isn't needed to build or run the app, so the test is skipped (with a
//! note) where `node` isn't installed.

use std::process::Command;

#[test]
fn lesson_link_rules() {
    let root = env!("CARGO_MANIFEST_DIR");
    let out = match Command::new("node")
        .args(["--test", "tests/js/"])
        .current_dir(root)
        .output()
    {
        Ok(out) => out,
        Err(e) => {
            eprintln!("skipped: node isn't installed ({e})");
            return;
        }
    };
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
