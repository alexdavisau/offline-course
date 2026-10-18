//! Runs the stdlib unittest suite that sits next to `sqlcheck.py`.

#![cfg(feature = "local")]

use std::process::Command;

#[test]
fn sqlcheck_unit_tests_pass() {
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new("python3")
        .args([
            "-I",
            "-B",
            "-m",
            "unittest",
            "discover",
            "-s",
            "modules/sql/_lib",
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
