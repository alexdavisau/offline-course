#![cfg(feature = "local")]

use std::fs;
use std::path::Path;

use trainer::validate::validate_module;

#[test]
fn every_bundled_module_validates() {
    let mut checked = 0;
    let mut entries: Vec<_> = fs::read_dir("modules")
        .expect("modules/ must exist")
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    entries.sort();
    for dir in entries {
        let r = validate_module(&dir);
        assert!(
            r.diagnostics.is_empty(),
            "{} has diagnostics: {:?}",
            dir.display(),
            r.diagnostics
        );
        assert!(r.lessons_checked > 0, "{} has no lessons", dir.display());
        checked += 1;
    }
    assert!(checked >= 2, "expected at least python and vim modules");
    assert!(Path::new("modules/python/module.toml").is_file());
}

/// Design §3.1: keys survive folder renames, so bundled lessons name theirs.
#[test]
fn bundled_lessons_have_stable_keys() {
    use trainer::module::load_module;
    for id in ["python", "vim", "neovim-config", "lua", "git", "rust"] {
        let m = load_module(&Path::new("modules").join(id)).unwrap();
        for l in m.lessons() {
            let text = fs::read_to_string(&l.file).unwrap();
            let declared = text
                .lines()
                .take_while(|line| !line.starts_with("# "))
                .any(|line| line.trim_start().starts_with("key ="));
            assert!(declared, "{}: no explicit key", l.file.display());
            assert!(
                !l.key.starts_with(|c: char| c.is_ascii_digit()),
                "{}: key {:?} has a number prefix",
                l.file.display(),
                l.key
            );
            assert_eq!(l.revision, 1, "{}", l.file.display());
        }
    }
}

/// Design §3.9: bundled modules name their card glyph.
#[test]
fn bundled_modules_set_their_glyph() {
    for (dir, glyph) in [
        ("modules/python", "py"),
        ("modules/vim", "vi"),
        ("modules/neovim-config", "nv"),
        ("modules/lua", "lu"),
        ("modules/git", "git"),
        ("modules/rust", "rs"),
    ] {
        let m = trainer::module::load_module(Path::new(dir)).unwrap();
        assert_eq!(m.glyph.as_deref(), Some(glyph), "{dir}");
    }
}
