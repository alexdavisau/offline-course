//! Runs the lesson-link tests in `tests/js/` with Node's built-in test runner.
//! Node isn't needed to build or run the app, so the test is skipped (with a
//! note) where `node` isn't installed.

use std::process::Command;

#[test]
fn lesson_link_rules() {
    let root = env!("CARGO_MANIFEST_DIR");
    // Each test file by name: Node 22 and later read a folder given to --test
    // as a module to load ("Cannot find module …/tests/js"), not as files to find.
    let mut files: Vec<String> = std::fs::read_dir(std::path::Path::new(root).join("tests/js"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".test.mjs"))
        .map(|n| format!("tests/js/{n}"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no tests/js/*.test.mjs files");
    let out = match Command::new("node")
        .arg("--test")
        .args(&files)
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
