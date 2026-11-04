//! Runs the stdlib unittest suite that sits next to the Regex course's
//! `regexcheck.py`.

#![cfg(feature = "local")]

use std::process::Command;

#[test]
fn regexcheck_unit_tests_pass() {
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new("python3")
        .args([
            "-I",
            "-B",
            "-m",
            "unittest",
            "discover",
            "-s",
            "modules/regex/_lib",
            "-p",
            "test_*.py",
        ])
        .current_dir(root)
        .output()
        .expect("python3 should run");
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
