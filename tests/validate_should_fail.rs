//! Should-fail answers (AUTHORING section 9): a lesson's
//! `solutions/<chapter>/<lesson>.should-fail.toml` lists wrong answers, and
//! `validate` runs each through the lesson's real check, which must refuse
//! it. The list is checked at its lines, and it travels in a package as a
//! plain file beside the solution folder (which is why older apps ignore it).

use std::fs;
use std::path::{Path, PathBuf};

use trainer::validate::validate_module;

const FIXTURE: &str = "tests/fixtures_should_fail";
const LISTS: [&str; 4] = [
    "solutions/01-basics/01-greet.should-fail.toml",
    "solutions/01-basics/02-pick.should-fail.toml",
    "solutions/01-basics/03-boxes.should-fail.toml",
    "solutions/01-basics/04-file.should-fail.toml",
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
    let root = t.path().join("should-fail");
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

/// The fixture with `list` written as the greet lesson's (an answer
/// lesson) should-fail file: its problems.
fn greet_with(list: &str) -> Vec<String> {
    let (_t, root) = fixture_copy();
    fs::write(root.join(LISTS[0]), list).unwrap();
    problems(&root)
}

#[test]
fn the_fixture_validates_and_counts_its_should_fail_answers() {
    let r = validate_module(Path::new(FIXTURE));
    assert!(r.diagnostics.is_empty(), "{:#?}", r.diagnostics);
    assert_eq!(r.lessons_checked, 4);
    assert_eq!(r.should_fail_checked, 5);
}

#[test]
fn a_module_without_lists_counts_none() {
    let r = validate_module(Path::new("tests/fixtures/mini"));
    assert!(r.diagnostics.is_empty(), "{:#?}", r.diagnostics);
    assert_eq!(r.should_fail_checked, 0);
}

#[test]
fn an_answer_the_check_accepts_is_reported_at_its_entry() {
    let p = greet_with(
        "[[fail]]\nwhy = \"capitalised\"\nanswer = \"Hello\"\n\n# the right one, by mistake\n[[fail]]\nwhy = \"actually right\"\nanswer = \"hello\"\n",
    );
    assert_eq!(p.len(), 1, "{p:#?}");
    assert!(
        p[0].ends_with(
            "01-greet.should-fail.toml:6: should-fail answer \"actually right\" passes — the check accepts it"
        ),
        "{p:#?}"
    );
}

#[test]
fn every_kind_of_lesson_reports_an_answer_that_passes() {
    let (_t, root) = fixture_copy();
    fs::write(
        root.join(LISTS[1]),
        "[[fail]]\nwhy = \"the key\"\nanswers = [\"a\"]\n",
    )
    .unwrap();
    fs::write(
        root.join(LISTS[2]),
        "[[fail]]\nwhy = \"the key\"\nanswers = [\"84.5\", \"PRIYA\"]\n",
    )
    .unwrap();
    fs::write(
        root.join(LISTS[3]),
        "[[fail]]\nwhy = \"the key\"\nfiles = { \"notes.txt\" = \"done\\n\" }\n",
    )
    .unwrap();
    let p = problems(&root);
    assert_eq!(p.len(), 3, "{p:#?}");
    for (got, lesson) in p.iter().zip(["02-pick", "03-boxes", "04-file"]) {
        assert!(
            got.contains(&format!(
                "{lesson}.should-fail.toml:1: should-fail answer \"the key\" passes"
            )),
            "{p:#?}"
        );
    }
}

#[test]
fn message_must_be_in_some_failure() {
    let p =
        greet_with("[[fail]]\nwhy = \"capitalised\"\nanswer = \"Hello\"\nmessage = \"too long\"\n");
    assert_eq!(p.len(), 1, "{p:#?}");
    assert!(
        p[0].ends_with(
            ":1: should-fail answer \"capitalised\" fails, but no failure says \"too long\""
        ),
        "{p:#?}"
    );
    // A project's goal messages count too.
    let (_t, root) = fixture_copy();
    fs::write(
        root.join(LISTS[2]),
        "[[fail]]\nwhy = \"forgot the tip\"\nanswers = [\"80\", \"priya\"]\nmessage = \"Total\"\n",
    )
    .unwrap();
    assert!(problems(&root).is_empty(), "{:#?}", problems(&root));
}

#[test]
fn static_problems_are_reported_at_their_lines() {
    let cases: &[(&str, &str)] = &[
        ("[[fail]\nwhy = \"x\"\n", "isn't valid TOML"),
        ("[[fail]]\nwhy = \"x\"\nanswer = \"hi\"\nwhom = 1\n", "unknown field `whom`"),
        ("# nothing yet\n", "lists no wrong answers — add a [[fail]] entry"),
        ("[[fail]]\nanswer = \"hi\"\n", ":1: a [[fail]] entry needs a why"),
        ("[[fail]]\nwhy = \"  \"\nanswer = \"hi\"\n", ":1: a [[fail]] entry needs a why"),
        (
            "[[fail]]\nwhy = \"same\"\nanswer = \"hi\"\n[[fail]]\nwhy = \"Same \"\nanswer = \"yo\"\n",
            ":4: the why \"Same\" is used twice",
        ),
        ("[[fail]]\nwhy = \"x\"\n", ":1: \"x\" needs one of answer, answers or files: this lesson takes answer"),
        (
            "[[fail]]\nwhy = \"x\"\nanswer = \"hi\"\nanswers = [\"hi\"]\n",
            ":1: \"x\" has more than one of answer, answers and files",
        ),
        (
            "[[fail]]\nwhy = \"x\"\nfiles = { \"a.txt\" = \"\" }\n",
            ":1: \"x\" uses files, but this lesson takes answer",
        ),
    ];
    for (list, want) in cases {
        let p = greet_with(list);
        assert!(
            p.len() == 1 && p[0].contains(want),
            "{list:?} should give {want:?}: {p:#?}"
        );
    }
}

#[test]
fn files_paths_stay_in_the_working_copy() {
    let (_t, root) = fixture_copy();
    for (path, want) in [
        ("../x", "has a `..` part"),
        ("/etc/x", "list paths inside the working copy"),
        ("a\\b", "has a backslash"),
        ("", "names no file"),
    ] {
        fs::write(
            root.join(LISTS[3]),
            format!("[[fail]]\nwhy = \"x\"\n[fail.files]\n{path:?} = \"no\"\n"),
        )
        .unwrap();
        let p = problems(&root);
        assert!(p.len() == 1 && p[0].contains(want), "{path:?}: {p:#?}");
    }
}

#[test]
fn at_most_fifty_entries() {
    let list: String = (0..51)
        .map(|i| format!("[[fail]]\nwhy = \"w{i}\"\nanswer = \"x{i}\"\n"))
        .collect();
    let p = greet_with(&list);
    assert_eq!(p.len(), 1, "{p:#?}");
    assert!(p[0].contains("51 wrong answers — at most 50"), "{p:#?}");
}

#[test]
fn stray_lists_are_reported() {
    let (_t, root) = fixture_copy();
    fs::write(
        root.join("solutions/01-basics/09-nope.should-fail.toml"),
        "[[fail]]\nwhy = \"x\"\nanswer = \"y\"\n",
    )
    .unwrap();
    fs::write(
        root.join("solutions/01-basics/01-greet/greet.should-fail.toml"),
        "",
    )
    .unwrap();
    // Straight under solutions/, not in its chapter's folder.
    fs::write(
        root.join("solutions/01-greet.should-fail.toml"),
        "[[fail]]\nwhy = \"x\"\nanswer = \"y\"\n",
    )
    .unwrap();
    let mut p = problems(&root);
    p.sort();
    assert_eq!(p.len(), 3, "{p:#?}");
    assert!(
        p.iter().any(|d| d.contains(
            "01-greet.should-fail.toml: a should-fail list goes in its chapter's folder"
        )),
        "{p:#?}"
    );
    assert!(
        p.iter().any(|d| {
            d.contains(
            "09-nope.should-fail.toml: no lesson folder 01-basics/09-nope for this should-fail list"
        )
        }),
        "{p:#?}"
    );
    assert!(
        p.iter().any(|d| d.contains(
            "greet.should-fail.toml: a should-fail list goes beside the solution folder"
        )),
        "{p:#?}"
    );
}

/// A wrong answer's files go on validate's scratch copy only.
#[test]
fn the_starter_is_untouched() {
    let (_t, root) = fixture_copy();
    assert!(problems(&root).is_empty());
    assert_eq!(
        fs::read_to_string(root.join("01-basics/04-file/notes.txt")).unwrap(),
        "todo\n"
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
        .filter(|p| p.ends_with(".should-fail.toml"))
        .collect();
    lists.sort();
    assert_eq!(lists, LISTS);
    assert!(course.skipped.is_empty(), "{:?}", course.skipped);
}

/// Install (the import's static checks) doesn't read the lists: a broken
/// one never refuses a course there, as on an app that predates them.
#[test]
fn install_ignores_the_lists() {
    let (_t, root) = fixture_copy();
    fs::write(root.join(LISTS[0]), "not toml [[").unwrap();
    let m = trainer::module::load_module(&root).unwrap();
    assert!(trainer::validate::static_problems(&m).is_empty());
}

#[test]
fn the_cli_counts_them_on_the_ok_line() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trainer"))
        .args(["validate", FIXTURE, "tests/fixtures/mini"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}");
    assert!(
        stdout.contains("ok: should-fail — 4 lessons, 5 should-fail answers\n"),
        "{stdout}"
    );
    // Unchanged without any.
    assert!(stdout.contains("ok: mini — 2 lessons\n"), "{stdout}");
}
