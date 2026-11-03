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

/// Gap S5: the `tr` lesson's `users-export.txt` keeps its Windows line
/// endings (CRLF) on disk, in a course package (`trainer pack`) and in a
/// download installed by the local app, so the lesson's `tr -d '\r'` has
/// something to delete. `.gitattributes` marks it `-text`, or the repo's
/// `* text=auto eol=lf` would strip them on checkout. The project's hidden
/// `shipments-b.csv`, which isn't a starter, travels the same way.
#[test]
fn crlf_fixture_and_hidden_csv_survive_pack_and_install() {
    use std::fs;
    use std::path::{Path, PathBuf};
    use trainer::module::load_module;
    use trainer::sync::bundle;

    const CRLF: &str = "08-text-power-tools/02-tr/users-export.txt";
    const HIDDEN: &str = "08-text-power-tools/11-csv-summary/shipments-b.csv";
    let module = Path::new(env!("CARGO_MANIFEST_DIR")).join("modules/shell");
    let disk = fs::read(module.join(CRLF)).unwrap();
    let lines = disk
        .split(|b| *b == b'\n')
        .filter(|l| !l.is_empty())
        .count();
    let crlf = disk.windows(2).filter(|w| w == b"\r\n").count();
    assert!(
        lines > 0 && crlf == lines,
        "{CRLF} should end every line with CRLF on disk: is its -text line in .gitattributes?"
    );
    let hidden = fs::read(module.join(HIDDEN)).unwrap();

    let packed = trainer::courses::pack::pack(&[PathBuf::from(&module)]).unwrap();
    let pkg = trainer::courses::package::read(&packed.zip).unwrap();
    let course = &pkg.bundles[0];
    let file = |rel: &str| {
        course
            .files
            .iter()
            .find(|(p, _)| p == rel)
            .map(|(_, b)| b.clone())
            .unwrap_or_else(|| panic!("{rel} isn't in the package"))
    };
    assert_eq!(file(CRLF), disk, "pack changed {CRLF}");
    assert_eq!(file(HIDDEN), hidden, "pack changed {HIDDEN}");

    let b = bundle::build(&load_module(&module).unwrap()).unwrap();
    let data = tempfile::tempdir().unwrap();
    let installed = bundle::install(data.path(), &b).unwrap();
    assert_eq!(
        fs::read(installed.join(CRLF)).unwrap(),
        disk,
        "install changed {CRLF}"
    );
    assert_eq!(
        fs::read(installed.join(HIDDEN)).unwrap(),
        hidden,
        "install changed {HIDDEN}"
    );
}
