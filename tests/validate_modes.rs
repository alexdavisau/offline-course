//! File modes in solutions (AUTHORING section 9): a lesson whose task is
//! `chmod` passes `validate` only with its `solutions/<chapter>/<lesson>.modes`
//! list, the list is checked at its lines, and it travels in a download and
//! a package as a plain file (which is why it isn't a dotfile: an app before
//! 0.15.0 refuses a bundle with any dotfile but `.removed`).

use std::fs;
use std::path::{Path, PathBuf};

use trainer::module::load_module;
use trainer::sync::bundle::{self, Bundle, BundleFile};
use trainer::theme::base64;
use trainer::validate::validate_module;

const FIXTURE: &str = "tests/fixtures_modes";
const LISTS: [&str; 2] = [
    "solutions/01-perms/01-lock-down.modes",
    "solutions/01-perms/02-backup.modes",
];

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

/// The fixture copied to a temp dir, for tests that alter it.
fn fixture_copy() -> (tempfile::TempDir, PathBuf) {
    let t = tempfile::tempdir().unwrap();
    let root = t.path().join("modes");
    copy_dir(Path::new(FIXTURE), &root);
    (t, root)
}

fn problems(root: &Path) -> Vec<String> {
    validate_module(root)
        .diagnostics
        .iter()
        .map(|d| d.to_string())
        .collect()
}

#[test]
fn the_fixture_validates_with_its_modes_lists() {
    let r = validate_module(Path::new(FIXTURE));
    assert!(r.diagnostics.is_empty(), "{:#?}", r.diagnostics);
    assert_eq!(r.lessons_checked, 2);
}

/// Without its lists, the same solutions fail: the overlay copies bytes
/// only. (Needs the `local` build, which runs `command` checks, and Unix
/// modes.)
#[cfg(all(unix, feature = "local"))]
#[test]
fn without_the_lists_the_solutions_fail() {
    assert!(validate_module(Path::new(FIXTURE)).notes.is_empty());
    let (_t, root) = fixture_copy();
    for l in LISTS {
        fs::remove_file(root.join(l)).unwrap();
    }
    let p = problems(&root);
    assert_eq!(p.len(), 2, "{p:#?}");
    // A modes-only lesson has no solution folder at all.
    assert!(
        p[0].contains("no solution in solutions/01-perms/01-lock-down/"),
        "{p:#?}"
    );
    assert!(
        p[1].contains("solution fails: kit/backup.sh is not -rwxr-x---"),
        "{p:#?}"
    );
}

/// A list with a wrong mode still fails the check: the modes are what the
/// check sees.
#[cfg(all(unix, feature = "local"))]
#[test]
fn a_wrong_mode_fails_the_check() {
    let (_t, root) = fixture_copy();
    fs::write(root.join(LISTS[1]), "755 kit/backup.sh\n").unwrap();
    let p = problems(&root);
    assert_eq!(p.len(), 1, "{p:#?}");
    assert!(p[0].contains("solution fails"), "{p:#?}");
}

#[test]
fn bad_lines_are_reported_at_their_lines() {
    let (_t, root) = fixture_copy();
    fs::write(
        root.join(LISTS[0]),
        "# lock it down\n744 kit/report.sh\n600 kit/secrets.env\n8 kit/x\n644 ../escape\n644 /etc/passwd\n644 kit/missing.txt\n",
    )
    .unwrap();
    let r = validate_module(&root);
    let at: Vec<(String, Option<usize>)> = r
        .diagnostics
        .iter()
        .map(|d| {
            (
                d.file.file_name().unwrap().to_string_lossy().into_owned(),
                d.line,
            )
        })
        .collect();
    let file = "01-lock-down.modes".to_string();
    assert_eq!(
        at,
        vec![
            (file.clone(), Some(4)),
            (file.clone(), Some(5)),
            (file.clone(), Some(6)),
            (file, Some(7)),
        ],
        "{:#?}",
        r.diagnostics
    );
}

#[test]
fn a_stray_list_and_a_dotfile_in_the_solution_are_reported() {
    let (_t, root) = fixture_copy();
    fs::write(
        root.join("solutions/01-perms/01-lock-dwon.modes"),
        "600 x\n",
    )
    .unwrap();
    fs::write(
        root.join("solutions/01-perms/02-backup/.modes"),
        "750 kit/backup.sh\n",
    )
    .unwrap();
    let p = problems(&root);
    assert!(
        p.iter()
            .any(|p| p.contains("no lesson folder 01-perms/01-lock-dwon")),
        "{p:#?}"
    );
    assert!(
        p.iter()
            .any(|p| p.contains("file modes go beside the solution folder")),
        "{p:#?}"
    );
}

#[test]
fn the_lists_travel_in_a_download_and_install() {
    let b = bundle::build(&load_module(Path::new(FIXTURE)).unwrap()).unwrap();
    let mut lists: Vec<&str> = b
        .files
        .iter()
        .map(|f| f.path.as_str())
        .filter(|p| p.ends_with(".modes"))
        .collect();
    lists.sort();
    assert_eq!(lists, LISTS);
    let data = tempfile::tempdir().unwrap();
    let installed = bundle::install(data.path(), &b).unwrap();
    for l in LISTS {
        assert_eq!(
            fs::read(installed.join(l)).unwrap(),
            fs::read(Path::new(FIXTURE).join(l)).unwrap()
        );
    }
}

/// Why the list isn't a dotfile in the solution folder: install refuses
/// any dotfile but `.removed`, and that rule is the same in 0.12.0 to
/// 0.14.0, so an older app would refuse the whole module.
#[test]
fn a_dotfile_list_would_be_refused_by_install() {
    let mut b: Bundle = bundle::build(&load_module(Path::new(FIXTURE)).unwrap()).unwrap();
    b.files.push(BundleFile {
        path: "solutions/01-perms/02-backup/.modes".into(),
        data_b64: base64::encode(b"750 kit/backup.sh\n"),
    });
    let data = tempfile::tempdir().unwrap();
    let errs = bundle::install(data.path(), &b).unwrap_err();
    assert!(
        errs.iter().any(|d| d.message.contains("dotfile")),
        "{errs:#?}"
    );
}

#[test]
fn the_lists_travel_in_a_package() {
    let packed = trainer::courses::pack::pack(&[PathBuf::from(FIXTURE)]).unwrap();
    let pkg = trainer::courses::package::read(&packed.zip).unwrap();
    let course = &pkg.bundles[0];
    let mut lists: Vec<&str> = course
        .files
        .iter()
        .map(|(p, _)| p.as_str())
        .filter(|p| p.ends_with(".modes"))
        .collect();
    lists.sort();
    assert_eq!(lists, LISTS);
    assert!(course.skipped.is_empty(), "{:?}", course.skipped);
}

/// The modes go on validate's scratch copy only: the lesson's own starter
/// files (what a learner's working copy is copied from) keep theirs.
#[cfg(all(unix, feature = "local"))]
#[test]
fn validate_leaves_the_starter_modes_alone() {
    use std::os::unix::fs::PermissionsExt;
    let (_t, root) = fixture_copy();
    let kit = root.join("01-perms/01-lock-down/kit");
    for f in ["report.sh", "secrets.env"] {
        fs::set_permissions(kit.join(f), fs::Permissions::from_mode(0o644)).unwrap();
    }
    let r = validate_module(&root);
    assert!(r.diagnostics.is_empty(), "{:#?}", r.diagnostics);
    for f in ["report.sh", "secrets.env"] {
        let mode = fs::metadata(kit.join(f)).unwrap().permissions().mode() & 0o7777;
        assert_eq!(mode, 0o644, "{f}");
    }
}

/// The shell course's Permissions and environment chapter: its four `chmod`
/// lessons pass `validate` only with their lists, and every other lesson is
/// unaffected. (The bundled module itself validates in the gates.)
#[cfg(all(unix, feature = "local"))]
#[test]
fn shell_chapter_6_needs_its_modes_lists() {
    const CH: &str = "solutions/06-permissions-and-environment";
    let t = tempfile::tempdir().unwrap();
    let root = t.path().join("shell");
    copy_dir(Path::new("modules/shell"), &root);
    let mut removed = Vec::new();
    for e in fs::read_dir(root.join(CH)).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "modes") {
            removed.push(p.file_name().unwrap().to_string_lossy().into_owned());
            fs::remove_file(p).unwrap();
        }
    }
    removed.sort();
    assert_eq!(
        removed,
        [
            "03-chmod.modes",
            "04-chmod-octal.modes",
            "11-path.modes",
            "12-kit-on-path.modes"
        ]
    );
    let p = problems(&root);
    assert_eq!(p.len(), 4, "{p:#?}");
    // The two modes-only lessons have no solution folder at all.
    assert!(
        p[0].contains("03-chmod/lesson.md: no solution in"),
        "{p:#?}"
    );
    assert!(
        p[1].contains("04-chmod-octal/lesson.md: no solution in"),
        "{p:#?}"
    );
    assert!(
        p[2].contains("11-path/lesson.md:7: solution fails: bin/depot-status isn't executable"),
        "{p:#?}"
    );
    assert!(
        p[3].contains("12-kit-on-path/lesson.md:9: solution fails: only you can run hello"),
        "{p:#?}"
    );
}
