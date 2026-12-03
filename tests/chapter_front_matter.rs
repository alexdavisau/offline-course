//! `_chapter.md` front matter (Plan 22, T2): `intro = true`, where it may
//! be, and that a chapter without front matter reads as before.

use std::fs;
use std::path::Path;
use trainer::module::load_module;

/// A copy of the `intro` fixture with `edit` applied, loaded.
fn load_edited(edit: impl FnOnce(&Path)) -> Result<trainer::module::Module, Vec<String>> {
    let dir = tempfile::tempdir().unwrap();
    let to = dir.path().join("intro");
    copy(Path::new("tests/fixtures_offline/intro"), &to);
    edit(&to);
    load_module(&to).map_err(|d| d.iter().map(|d| d.to_string()).collect())
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

fn intro(at: &Path, chapter: &str, title: &str) {
    fs::write(
        at.join(chapter).join("_chapter.md"),
        format!("+++\nintro = true\n+++\n# {title}\n"),
    )
    .unwrap();
}

#[test]
fn intro_fixture_loads() {
    let m = load_edited(|_| {}).unwrap();
    let flags: Vec<bool> = m.chapters.iter().map(|c| c.intro).collect();
    assert_eq!(flags, [true, false, false, false]);
}

#[test]
fn intro_needs_complete_when() {
    let errs = load_edited(|d| {
        let toml = fs::read_to_string(d.join("module.toml")).unwrap();
        let cut = toml.split("[certificate]").next().unwrap().to_string();
        fs::write(d.join("module.toml"), cut).unwrap();
    })
    .unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("`intro` needs routes")),
        "{errs:?}"
    );
}

#[test]
fn intro_after_a_route_is_refused() {
    let errs = load_edited(|d| intro(d, "03-nosql", "Without SQL")).unwrap_err();
    assert!(
        errs.iter()
            .any(|e| e.contains("03-nosql") && e.contains("before every route chapter")),
        "{errs:?}"
    );
}

#[test]
fn intro_on_the_closing_part_is_refused() {
    let errs = load_edited(|d| intro(d, "04-closing", "Closing")).unwrap_err();
    assert!(errs.iter().any(|e| e.contains("closing part")), "{errs:?}");
}

#[test]
fn unknown_chapter_key_is_refused() {
    let errs = load_edited(|d| {
        fs::write(
            d.join("02-sql/_chapter.md"),
            "+++\nintro = true\nroute = \"sql\"\n+++\n# SQL\n",
        )
        .unwrap()
    })
    .unwrap_err();
    assert!(
        errs.iter()
            .any(|e| e.contains("02-sql") && e.contains("route")),
        "{errs:?}"
    );
}

#[test]
fn unclosed_front_matter_is_refused() {
    let errs = load_edited(|d| {
        fs::write(d.join("02-sql/_chapter.md"), "+++\nintro = true\n# SQL\n").unwrap()
    })
    .unwrap_err();
    assert!(errs.iter().any(|e| e.contains("closing +++")), "{errs:?}");
}

/// Review: an older app would read a TOML comment as the chapter's `# `
/// title, so front matter comments are refused.
#[test]
fn comment_in_chapter_front_matter_is_refused() {
    let errs = load_edited(|d| {
        fs::write(
            d.join("01-intro/_chapter.md"),
            "+++\n# every route starts here\nintro = true\n+++\n# Before you start\n",
        )
        .unwrap()
    })
    .unwrap_err();
    assert!(
        errs.iter()
            .any(|e| e.contains("01-intro") && e.contains("no comments")),
        "{errs:?}"
    );
}
