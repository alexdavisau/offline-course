use std::fs;
use std::path::Path;
use std::process::Command;

use trainer::validate::validate_module;

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

fn fixture_copy() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    copy_dir(Path::new("tests/fixtures/mini"), t.path());
    t
}

#[test]
fn fixture_validates_clean() {
    // Deliberately a relative path: checks must be given absolute paths.
    let r = validate_module(Path::new("tests/fixtures/mini"));
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    assert_eq!(r.module_id.as_deref(), Some("mini"));
    assert_eq!(r.lessons_checked, 2);
}

#[test]
fn starter_that_passes_is_flagged() {
    let t = fixture_copy();
    fs::write(t.path().join("01-basics/02-file/notes.txt"), "done\n").unwrap();
    let r = validate_module(t.path());
    assert_eq!(r.diagnostics.len(), 1, "{:?}", r.diagnostics);
    let msg = r.diagnostics[0].to_string();
    assert!(msg.contains("lesson.md:"), "{msg}");
    assert!(msg.contains("starter already passes"), "{msg}");
}

#[test]
fn missing_solution_flagged() {
    let t = fixture_copy();
    fs::remove_dir_all(t.path().join("solutions/01-basics/02-file")).unwrap();
    let r = validate_module(t.path());
    assert_eq!(r.diagnostics.len(), 1, "{:?}", r.diagnostics);
    assert!(r.diagnostics[0]
        .to_string()
        .contains("no solution in solutions/01-basics/02-file/"));
}

#[test]
fn reviewer_edit_breaks_then_restores() {
    let t = fixture_copy();
    let lesson = t.path().join("01-basics/01-hello/lesson.md");
    let original = fs::read_to_string(&lesson).unwrap();
    fs::write(
        &lesson,
        original.replace("expected = \"hello\"", "expected = \"goodbye\""),
    )
    .unwrap();
    let r = validate_module(t.path());
    assert!(
        r.diagnostics.iter().any(
            |d| d.to_string().contains("lesson.md:") && d.message.starts_with("solution fails")
        ),
        "{:?}",
        r.diagnostics
    );
    fs::write(&lesson, original).unwrap();
    assert!(validate_module(t.path()).diagnostics.is_empty());
}

#[test]
fn cli_exit_codes() {
    let bin = env!("CARGO_BIN_EXE_trainer");
    let ok = Command::new(bin)
        .args(["validate", "tests/fixtures/mini"])
        .output()
        .unwrap();
    assert_eq!(ok.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&ok.stdout).contains("ok: mini — 2 lessons"));

    let t = fixture_copy();
    fs::remove_dir_all(t.path().join("solutions/01-basics/02-file")).unwrap();
    let bad = Command::new(bin)
        .arg("validate")
        .arg(t.path())
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&bad.stdout).contains("1 problems"));

    let none = Command::new(bin).arg("validate").output().unwrap();
    assert_eq!(none.status.code(), Some(2));
}
