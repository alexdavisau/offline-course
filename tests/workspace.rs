use std::path::Path;
use trainer::module::{load_module, Lesson, Module};
use trainer::workspace::{Workspace, WorkspaceError};

fn fixture() -> Module {
    load_module(Path::new("tests/fixtures/mini")).unwrap()
}

fn lesson(m: &Module) -> Lesson {
    m.lesson("02-file").unwrap().clone()
}

#[test]
fn ensure_copies_starters() {
    let (m, data) = (fixture(), tempfile::tempdir().unwrap());
    let l = lesson(&m);
    let ws = Workspace::new(data.path());
    let dir = ws.ensure("u1", &m, &l).unwrap();
    assert_eq!(dir, data.path().join("work/u1/mini/02-file"));
    let starter = std::fs::read_to_string(l.dir.join("notes.txt")).unwrap();
    assert_eq!(ws.read("u1", &m, &l, "notes.txt").unwrap(), starter);
}

#[test]
fn edits_survive_ensure() {
    let (m, data) = (fixture(), tempfile::tempdir().unwrap());
    let l = lesson(&m);
    let ws = Workspace::new(data.path());
    ws.ensure("u1", &m, &l).unwrap();
    ws.write("u1", &m, &l, "notes.txt", "mine\n").unwrap();
    ws.ensure("u1", &m, &l).unwrap();
    assert_eq!(ws.read("u1", &m, &l, "notes.txt").unwrap(), "mine\n");
}

#[test]
fn reset_restores_starter() {
    let (m, data) = (fixture(), tempfile::tempdir().unwrap());
    let l = lesson(&m);
    let ws = Workspace::new(data.path());
    ws.ensure("u1", &m, &l).unwrap();
    ws.write("u1", &m, &l, "notes.txt", "mine\n").unwrap();
    ws.reset("u1", &m, &l).unwrap();
    let starter = std::fs::read_to_string(l.dir.join("notes.txt")).unwrap();
    assert_eq!(ws.read("u1", &m, &l, "notes.txt").unwrap(), starter);
}

#[test]
fn write_non_editable_rejected() {
    let (m, data) = (fixture(), tempfile::tempdir().unwrap());
    let l = lesson(&m);
    let ws = Workspace::new(data.path());
    ws.ensure("u1", &m, &l).unwrap();
    for name in ["../x", "Cargo.toml"] {
        let r = ws.write("u1", &m, &l, name, "x");
        assert!(matches!(r, Err(WorkspaceError::NotEditable(_))), "{name}");
    }
    assert!(!data.path().join("work/u1/mini/x").exists());
}

#[test]
fn answer_txt_always_writable() {
    let (m, data) = (fixture(), tempfile::tempdir().unwrap());
    let l = m.lesson("01-hello").unwrap().clone();
    let ws = Workspace::new(data.path());
    ws.ensure("u1", &m, &l).unwrap();
    ws.write("u1", &m, &l, "answer.txt", "hi").unwrap();
    assert_eq!(ws.read("u1", &m, &l, "answer.txt").unwrap(), "hi");
}

#[test]
fn bad_learner_id_rejected() {
    let (m, data) = (fixture(), tempfile::tempdir().unwrap());
    let l = lesson(&m);
    let ws = Workspace::new(data.path());
    for bad in ["../evil", "/tmp/x", "", ".", "a/b"] {
        assert!(ws.ensure(bad, &m, &l).is_err(), "{bad}");
        assert!(ws.reset(bad, &m, &l).is_err(), "{bad}");
    }
    assert!(!data.path().join("evil").exists());
    assert!(!data.path().parent().unwrap().join("evil").exists());
    assert!(!data.path().join("work").exists());
}
