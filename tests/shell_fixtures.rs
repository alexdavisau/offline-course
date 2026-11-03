//! The shell module's generated fixtures, solutions and check literals match
//! `modules/shell/_lib/make_fixtures.py`: a hand edit to a generated log, or a
//! literal in a check.sh that drifts from the data, fails here. Unix only: the
//! generator runs the fixture scripts under `sh`.

#![cfg(all(feature = "local", unix))]

use std::process::Command;

#[test]
fn shell_fixtures_match_the_generator() {
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new("python3")
        .args(["-I", "-B", "modules/shell/_lib/make_fixtures.py", "--check"])
        .current_dir(root)
        .output()
        .expect("python3 should run");
    assert!(
        out.status.success(),
        "run python3 modules/shell/_lib/make_fixtures.py to regenerate, then review the diff:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
