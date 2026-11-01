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

#[cfg(unix)]
#[test]
fn workspace_refuses_symlinked_component() {
    let (m, data) = (fixture(), tempfile::tempdir().unwrap());
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("notes.txt"), "secret").unwrap();
    let l = lesson(&m);
    let ws = Workspace::new(data.path());
    let dir = ws.ensure("u1", &m, &l).unwrap();
    // `notes.txt` itself, then a folder, each swapped for a link out.
    std::fs::remove_file(dir.join("notes.txt")).unwrap();
    std::os::unix::fs::symlink(outside.path().join("notes.txt"), dir.join("notes.txt")).unwrap();
    assert!(ws.read("u1", &m, &l, "notes.txt").is_err());
    assert!(ws.write("u1", &m, &l, "notes.txt", "x").is_err());

    let mut l2 = l.clone();
    l2.editable = vec!["src/notes.txt".into()];
    std::os::unix::fs::symlink(outside.path(), dir.join("src")).unwrap();
    assert!(ws.read("u1", &m, &l2, "src/notes.txt").is_err());
    assert!(ws.write("u1", &m, &l2, "src/notes.txt", "x").is_err());
    assert_eq!(
        std::fs::read_to_string(outside.path().join("notes.txt")).unwrap(),
        "secret"
    );
}

#[cfg(unix)]
#[test]
fn reset_does_not_follow_symlinked_lesson_dir() {
    let (m, data) = (fixture(), tempfile::tempdir().unwrap());
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("keep.txt"), "mine").unwrap();
    let l = lesson(&m);
    let ws = Workspace::new(data.path());
    let parent = data.path().join("work/u1/mini");
    std::fs::create_dir_all(&parent).unwrap();
    std::os::unix::fs::symlink(outside.path(), parent.join(&l.key)).unwrap();
    assert!(ws.reset("u1", &m, &l).is_err());
    assert!(ws.ensure("u1", &m, &l).is_err());
    assert_eq!(
        std::fs::read_to_string(outside.path().join("keep.txt")).unwrap(),
        "mine"
    );
    assert!(parent.join(&l.key).is_symlink());
}
