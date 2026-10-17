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
