//! A terminal lesson's `[setup]` (AUTHORING section 8.1.1) and a solution's
//! steps (section 9): the lesson starts from a seeded Git repository, which
//! no starter file can carry, and `validate` sets it up before running the
//! starter, the solution and each should-fail answer.

use std::fs;
use std::path::{Path, PathBuf};

use trainer::module::load_module;
use trainer::validate::validate_module;

const FIXTURE: &str = "tests/fixtures_setup_hook";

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

fn fixture_copy() -> (tempfile::TempDir, PathBuf) {
    let t = tempfile::tempdir().unwrap();
    let root = t.path().join("hook");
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

fn load_errors(root: &Path) -> Vec<String> {
    match load_module(root) {
        Ok(_) => vec![],
        Err(d) => d.iter().map(|d| d.to_string()).collect(),
    }
}

/// Replaces `from` with `to` in the fixture copy's lesson file.
fn edit(root: &Path, lesson: &str, from: &str, to: &str) {
    let p = root.join("01-git").join(lesson).join("lesson.md");
    let text = fs::read_to_string(&p).unwrap();
    assert!(text.contains(from), "{from:?} not in {}", p.display());
    fs::write(&p, text.replacen(from, to, 1)).unwrap();
}

#[test]
fn setup_is_for_terminal_lessons_with_a_command_and_a_sane_timeout() {
    let (_t, root) = fixture_copy();
    edit(
        &root,
        "01-first-commit",
        "work_area = \"terminal\"",
        "work_area = \"editor\"",
    );
    let e = load_errors(&root);
    assert!(
        e.iter()
            .any(|d| d
                .ends_with("01-first-commit/lesson.md:6: [setup] is only for terminal lessons")),
        "{e:#?}"
    );

    let (_t, root) = fixture_copy();
    edit(
        &root,
        "01-first-commit",
        "run = [\"sh\", \"$LESSON_DIR/setup.sh\"]",
        "run = []",
    );
    let e = load_errors(&root);
    assert!(
        e.iter()
            .any(|d| d.ends_with("[setup] needs `run`: a program and its arguments")),
        "{e:#?}"
    );

    for secs in ["0", "61"] {
        let (_t, root) = fixture_copy();
        edit(
            &root,
            "02-second-commit",
            "timeout_secs = 20",
            &format!("timeout_secs = {secs}"),
        );
        let e = load_errors(&root);
        assert!(
            e.iter()
                .any(|d| d.ends_with("[setup] timeout_secs must be 1 to 60")),
            "{secs}: {e:#?}"
        );
    }

    let (_t, root) = fixture_copy();
    edit(
        &root,
        "02-second-commit",
        "timeout_secs = 20",
        "timeout = 20",
    );
    let e = load_errors(&root);
    assert!(
        e.iter()
            .any(|d| d.contains("unknown key `timeout` in [setup]")),
        "{e:#?}"
    );
}

#[test]
fn steps_belong_to_terminal_lessons_and_name_a_lesson_folder() {
    let (_t, root) = fixture_copy();
    fs::write(root.join("solutions/01-git/03-nothing.steps.sh"), "true\n").unwrap();
    let p = problems(&root);
    assert!(
        p.iter().any(|d| d
            .contains("03-nothing.steps.sh: no lesson folder 01-git/03-nothing for these steps")),
        "{p:#?}"
    );
}

/// The rest run Git, so they need the `local` build and a Unix shell.
#[cfg(all(unix, feature = "local"))]
mod with_git {
    use super::*;
    use trainer::validate::{start_lesson, StartError};
    use trainer::workspace::{pending_marker, PrepareError, Workspace};

    #[test]
    fn the_fixture_validates_with_setup_steps_and_should_fail_steps() {
        let r = validate_module(Path::new(FIXTURE));
        assert!(r.diagnostics.is_empty(), "{:#?}", r.diagnostics);
        assert_eq!(r.lessons_checked, 2);
        assert_eq!(r.should_fail_checked, 2);
    }

    #[test]
    fn without_its_steps_the_solution_fails() {
        let (_t, root) = fixture_copy();
        fs::remove_file(root.join("solutions/01-git/01-first-commit.steps.sh")).unwrap();
        let p = problems(&root);
        assert!(
            p.iter().any(|d| d.contains("01-first-commit/lesson.md")
                && d.contains("no solution in solutions/01-git/01-first-commit/")),
            "{p:#?}"
        );
        // Files alone (the overlay) don't make commits either.
        let (_t, root) = fixture_copy();
        fs::remove_file(root.join("solutions/01-git/02-second-commit.steps.sh")).unwrap();
        let p = problems(&root);
        assert!(
            p.iter()
                .any(|d| d.contains("solution fails: there should be two commits")),
            "{p:#?}"
        );
    }

    #[test]
    fn without_setup_there_is_no_repository_to_commit_to() {
        let (_t, root) = fixture_copy();
        fs::write(root.join("01-git/01-first-commit/setup.sh"), "true\n").unwrap();
        let p = problems(&root);
        assert!(p.iter().any(|d| d.contains("solution steps solutions/01-git/01-first-commit.steps.sh: the steps failed (exit code 128)")), "{p:#?}");
    }

    #[test]
    fn a_setup_that_fails_is_reported_with_its_reason() {
        let (_t, root) = fixture_copy();
        fs::write(
            root.join("01-git/01-first-commit/setup.sh"),
            "echo 'no recipes here' >&2\nexit 3\n",
        )
        .unwrap();
        let p = problems(&root);
        assert!(
            p.iter().any(
                |d| d.ends_with("setup fails: the setup failed (exit code 3): no recipes here")
            ),
            "{p:#?}"
        );
        // Never "starter already passes": a starter that wasn't set up fails.
        assert!(
            !p.iter().any(|d| d.contains("starter already passes")),
            "{p:#?}"
        );
    }

    #[test]
    fn a_setup_that_hangs_is_stopped() {
        let (_t, root) = fixture_copy();
        edit(
            &root,
            "02-second-commit",
            "timeout_secs = 20",
            "timeout_secs = 1",
        );
        fs::write(root.join("01-git/02-second-commit/setup.sh"), "sleep 30\n").unwrap();
        let p = problems(&root);
        assert!(
            p.iter()
                .any(|d| d.ends_with("setup fails: the setup took longer than 1 s")),
            "{p:#?}"
        );
    }

    #[test]
    fn a_should_fail_answer_the_check_accepts_is_reported() {
        let (_t, root) = fixture_copy();
        fs::write(
            root.join("solutions/01-git/01-first-commit.should-fail.toml"),
            "[[fail]]\nwhy = \"right after all\"\nsteps = \"git add pancakes.md && git commit -q -m x\"\n",
        )
        .unwrap();
        let p = problems(&root);
        assert!(
            p.iter().any(|d| d.ends_with("01-first-commit.should-fail.toml:1: should-fail answer \"right after all\" passes — the check accepts it")),
            "{p:#?}"
        );
    }

    #[test]
    fn steps_on_a_lesson_that_isnt_terminal_are_a_problem() {
        let (_t, root) = fixture_copy();
        // An answer lesson beside them, with steps it can't use.
        let dir = root.join("01-git/00-what");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("lesson.md"), "+++\nkey = \"what\"\nwork_area = \"answer\"\n\n[check]\ntype = \"answer\"\nexpected = \"snapshot\"\n+++\n# What\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nT.\n\n## Check\n\nC.\n").unwrap();
        fs::create_dir_all(root.join("solutions/01-git/00-what")).unwrap();
        fs::write(
            root.join("solutions/01-git/00-what/answer.txt"),
            "snapshot\n",
        )
        .unwrap();
        fs::write(root.join("solutions/01-git/00-what.steps.sh"), "true\n").unwrap();
        let p = problems(&root);
        assert!(
            p.iter().any(|d| d.ends_with("00-what.steps.sh: solution steps are only for terminal lessons, whose learner types commands")),
            "{p:#?}"
        );
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    #[test]
    fn the_working_copy_is_set_up_once_and_again_after_reset() {
        let data = tempfile::tempdir().unwrap();
        let m = load_module(Path::new(FIXTURE)).unwrap();
        let l = m.lesson("second-commit").unwrap();
        let ws = Workspace::new(data.path());

        // `ensure` (sync, file reads) copies starters only, and marks it.
        let dir = ws.ensure("u1", &m, l).unwrap();
        assert!(pending_marker(&dir).is_file());
        assert!(!dir.join(".git").exists(), "ensure ran the setup");
        assert_eq!(
            pending_marker(&dir).parent(),
            dir.parent(),
            "the marker is beside the copy"
        );

        let dir = ws.prepare("u1", &m, l).unwrap();
        assert!(!pending_marker(&dir).exists());
        assert_eq!(git(&dir, &["log", "--format=%s"]), "Start the recipe book");
        assert_eq!(git(&dir, &["config", "user.name"]), "Sam Learner");
        // Fixed dates: the same commit on every computer.
        let first = git(&dir, &["rev-parse", "HEAD"]);

        // Set up already: the learner's work stays.
        fs::write(dir.join("notes.txt"), "mine\n").unwrap();
        let dir = ws.prepare("u1", &m, l).unwrap();
        assert!(dir.join("notes.txt").is_file());

        // Reset starts again: pending, then set up afresh.
        let dir = ws.reset("u1", &m, l).unwrap();
        assert!(pending_marker(&dir).is_file());
        assert!(!dir.join("notes.txt").exists());
        let dir = ws.prepare("u1", &m, l).unwrap();
        assert_eq!(git(&dir, &["rev-parse", "HEAD"]), first);
    }

    #[test]
    fn a_copy_left_half_set_up_is_made_again() {
        let data = tempfile::tempdir().unwrap();
        let m = load_module(Path::new(FIXTURE)).unwrap();
        let l = m.lesson("second-commit").unwrap();
        let ws = Workspace::new(data.path());
        let dir = ws.ensure("u1", &m, l).unwrap();
        // As if the app quit mid-setup: the marker is still there.
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::write(dir.join("half.txt"), "x").unwrap();
        let dir = ws.prepare("u1", &m, l).unwrap();
        assert!(!dir.join("half.txt").exists());
        assert_eq!(git(&dir, &["rev-list", "--count", "HEAD"]), "1");
    }

    #[test]
    fn a_failed_setup_leaves_no_working_copy_and_tries_again() {
        let (_t, root) = fixture_copy();
        let setup = root.join("01-git/02-second-commit/setup.sh");
        fs::write(&setup, "echo 'disk full' >&2\nexit 1\n").unwrap();
        let data = tempfile::tempdir().unwrap();
        let m = load_module(&root).unwrap();
        let l = m.lesson("second-commit").unwrap();
        let ws = Workspace::new(data.path());
        let err = ws.prepare("u1", &m, l).unwrap_err();
        assert!(matches!(err, PrepareError::Setup(_)));
        assert_eq!(
            err.to_string(),
            "This lesson's setup didn't work: the setup failed (exit code 1): disk full"
        );
        let dir = ws.dir("u1", &m, l).unwrap();
        assert!(!dir.exists(), "a half-made copy was left");

        fs::copy(
            Path::new(FIXTURE).join("01-git/02-second-commit/setup.sh"),
            &setup,
        )
        .unwrap();
        let dir = ws.prepare("u1", &m, l).unwrap();
        assert_eq!(git(&dir, &["rev-list", "--count", "HEAD"]), "1");
    }

    #[test]
    fn a_lesson_without_setup_is_never_marked() {
        let data = tempfile::tempdir().unwrap();
        let m = load_module(Path::new("tests/fixtures_modes")).unwrap();
        let l = m.lesson("lock-down").unwrap();
        let ws = Workspace::new(data.path());
        let dir = ws.prepare("u1", &m, l).unwrap();
        assert!(!pending_marker(&dir).exists());
        assert!(dir.join("kit/report.sh").is_file());
    }

    #[test]
    fn trainer_start_makes_a_set_up_copy_in_a_new_or_empty_folder() {
        let t = tempfile::tempdir().unwrap();
        let work = t.path().join("try");
        start_lesson(Path::new(FIXTURE), "first-commit", &work).unwrap();
        assert!(work.join("pancakes.md").is_file());
        assert_eq!(git(&work, &["config", "user.email"]), "sam@example.com");
        // `trainer check` then sees what the learner would.
        let o = trainer::validate::check_lesson(Path::new(FIXTURE), "first-commit", &work, None)
            .unwrap();
        assert!(!o.passed);
        git(&work, &["add", "pancakes.md"]);
        git(&work, &["commit", "-q", "-m", "Add"]);
        let o = trainer::validate::check_lesson(Path::new(FIXTURE), "first-commit", &work, None)
            .unwrap();
        assert!(o.passed, "{:?}", o.failures);

        // Not over a folder with anything in it.
        match start_lesson(Path::new(FIXTURE), "first-commit", &work) {
            Err(StartError::Refused(e)) => {
                assert!(format!("{e:?}").contains("isn't empty"), "{e:?}")
            }
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn steps_inside_a_solution_folder_are_a_problem() {
    let (_t, root) = fixture_copy();
    fs::write(
        root.join("solutions/01-git/02-second-commit/x.steps.sh"),
        "true\n",
    )
    .unwrap();
    let p = problems(&root);
    assert!(
        p.iter().any(|d| d.contains("x.steps.sh: solution steps go beside the solution folder, in solutions/01-git/02-second-commit.steps.sh")),
        "{p:#?}"
    );
}

#[cfg(all(unix, feature = "local"))]
#[test]
fn two_prepares_at_once_set_up_once() {
    use trainer::workspace::Workspace;
    let data = tempfile::tempdir().unwrap();
    let m = load_module(Path::new(FIXTURE)).unwrap();
    let ws = std::sync::Arc::new(Workspace::new(data.path()));
    let (a, b) = (ws.clone(), ws.clone());
    let m2 = m.clone();
    let t = std::thread::spawn(move || {
        a.prepare("u1", &m2, m2.lesson("second-commit").unwrap())
            .unwrap()
    });
    let d1 = b
        .prepare("u1", &m, m.lesson("second-commit").unwrap())
        .unwrap();
    let d2 = t.join().unwrap();
    assert_eq!(d1, d2);
    fs::write(d1.join("mine.txt"), "x").unwrap();
    // A third, after both: set up already, so the learner's file stays.
    ws.prepare("u1", &m, m.lesson("second-commit").unwrap())
        .unwrap();
    assert!(d1.join("mine.txt").is_file());
}
