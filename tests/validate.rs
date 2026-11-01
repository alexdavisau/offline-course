use std::fs;
use std::path::Path;
use std::process::Command;

use trainer::validate::validate_module;

/// A diagnostic as text with `/` between folders on every OS, so an
/// expected `02-file/lesson.md:3:` matches a Windows path too.
fn slashed(d: impl std::fmt::Display) -> String {
    d.to_string().replace('\\', "/")
}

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
    let msg = slashed(&r.diagnostics[0]);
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
        r.diagnostics
            .iter()
            .any(|d| slashed(d).contains("lesson.md:") && d.message.starts_with("solution fails")),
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

#[cfg(feature = "local")]
#[test]
fn command_check_validates_via_relative_path() {
    // A command check runs with cwd = work dir, so relative MODULE_DIR/LESSON_DIR would break.
    // The module lives in the system temp dir and is reached by a relative path from the
    // test's cwd, so the test needs no `./target` (a worktree with its own CARGO_TARGET_DIR
    // has none) and leaves nothing in the repo.
    // On Windows the system temp folder is usually on another drive (C:) than the checkout
    // (D: on CI), and no relative path crosses drives, so the module goes below the cwd there.
    let base = if cfg!(windows) {
        tempfile::tempdir_in(".").unwrap()
    } else {
        tempfile::tempdir().unwrap()
    };
    let root = base.path().join("mod");
    let lesson = root.join("01-a/01-x");
    let sol = root.join("solutions/01-a/01-x");
    fs::create_dir_all(&lesson).unwrap();
    fs::create_dir_all(&sol).unwrap();
    fs::write(
        root.join("module.toml"),
        "id = \"rel\"\nversion = \"0.1.0\"\ntitle = \"Rel\"\nkind = \"tech\"\nsummary = \"s\"\n",
    )
    .unwrap();
    fs::write(root.join("01-a/_chapter.md"), "# A\n").unwrap();
    fs::write(
        lesson.join("lesson.md"),
        "+++\nwork_area = \"terminal\"\nproject = true\n\n[check]\ntype = \"command\"\nrun = [\"sh\", \"-c\", \"test -f \\\"$LESSON_DIR/lesson.md\\\" && test -d \\\"$MODULE_DIR\\\" && test -f \\\"$WORK_DIR/ok.txt\\\"\"]\n+++\n# X\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nDo it.\n\n## Check\n\nok.txt exists.\n",
    )
    .unwrap();
    fs::write(sol.join("ok.txt"), "x\n").unwrap();
    let rel = relative_from_cwd(&root);
    assert!(rel.is_relative());
    assert!(rel.join("module.toml").is_file(), "{rel:?}");
    let r = validate_module(&rel);
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    assert_eq!(r.lessons_checked, 1);
}

/// `path` as a relative path from the current directory (`../../..` up to
/// the common ancestor, then down), with symlinks such as macOS's `/var`
/// resolved on both sides.
#[cfg(feature = "local")]
fn relative_from_cwd(path: &Path) -> std::path::PathBuf {
    let here = std::env::current_dir().unwrap().canonicalize().unwrap();
    let there = path.canonicalize().unwrap();
    let common = here
        .components()
        .zip(there.components())
        .take_while(|(a, b)| a == b)
        .count();
    let mut rel = std::path::PathBuf::new();
    for _ in common..here.components().count() {
        rel.push("..");
    }
    for c in there.components().skip(common) {
        rel.push(c);
    }
    rel
}

#[test]
fn escaping_editable_is_not_followed_even_if_loader_bypassed() {
    use trainer::module::load_module;
    use trainer::validate::run_against_starter;
    let t = fixture_copy();
    let mut m = load_module(t.path()).unwrap();
    let outside = t.path().join("outside.txt");
    fs::write(&outside, "secret").unwrap();
    let mut l = m.lesson("02-file").unwrap().clone();
    l.editable = vec!["../../outside.txt".into()];
    m.chapters[0].lessons[1] = l.clone();
    let o = run_against_starter(&m, &l);
    assert!(!o.passed);
    assert_eq!(fs::read_to_string(&outside).unwrap(), "secret");
}

#[test]
fn editable_without_starter_flagged() {
    let t = fixture_copy();
    fs::remove_file(t.path().join("01-basics/02-file/notes.txt")).unwrap();
    let r = validate_module(t.path());
    assert_eq!(r.diagnostics.len(), 1, "{:?}", r.diagnostics);
    let msg = slashed(&r.diagnostics[0]);
    assert!(msg.contains("02-file/lesson.md:3:"), "{msg}");
    assert!(msg.contains("no starter file"), "{msg}");
    assert!(msg.contains("notes.txt"), "{msg}");
}

#[test]
fn answer_lesson_needs_no_answer_txt_starter() {
    let t = fixture_copy();
    let p = t.path().join("01-basics/01-hello/lesson.md");
    let s =
        fs::read_to_string(&p)
            .unwrap()
            .replacen("+++\n", "+++\neditable = [\"answer.txt\"]\n", 1);
    fs::write(&p, s).unwrap();
    let r = validate_module(t.path());
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
}

const PROJECT_RULE: &str = "the last lesson in a chapter must be a project (set `project = true`)";

fn edit(path: &Path, from: &str, to: &str) {
    let s = fs::read_to_string(path).unwrap();
    assert!(s.contains(from), "{from:?} not in {}", path.display());
    fs::write(path, s.replacen(from, to, 1)).unwrap();
}

#[test]
fn chapter_without_a_project_is_flagged_on_its_last_lesson() {
    let t = fixture_copy();
    edit(
        &t.path().join("01-basics/02-file/lesson.md"),
        "project = true\n",
        "",
    );
    let r = validate_module(t.path());
    assert_eq!(r.diagnostics.len(), 1, "{:?}", r.diagnostics);
    let msg = slashed(&r.diagnostics[0]);
    // No `project` key: point at the first front-matter line.
    assert!(msg.contains("02-file/lesson.md:2: "), "{msg}");
    assert!(msg.ends_with(PROJECT_RULE), "{msg}");
}

#[test]
fn project_false_is_flagged_at_its_line() {
    let t = fixture_copy();
    edit(
        &t.path().join("01-basics/02-file/lesson.md"),
        "project = true",
        "project = false",
    );
    let r = validate_module(t.path());
    assert_eq!(r.diagnostics.len(), 1, "{:?}", r.diagnostics);
    let msg = slashed(&r.diagnostics[0]);
    assert!(msg.contains("02-file/lesson.md:4: "), "{msg}");
    assert!(msg.ends_with(PROJECT_RULE), "{msg}");
}

#[test]
fn a_project_earlier_in_the_chapter_does_not_count() {
    let t = fixture_copy();
    edit(
        &t.path().join("01-basics/02-file/lesson.md"),
        "project = true\n",
        "",
    );
    edit(
        &t.path().join("01-basics/01-hello/lesson.md"),
        "work_area = \"answer\"\n",
        "work_area = \"answer\"\nproject = true\n",
    );
    let r = validate_module(t.path());
    assert_eq!(r.diagnostics.len(), 1, "{:?}", r.diagnostics);
    let msg = slashed(&r.diagnostics[0]);
    assert!(msg.contains("02-file/lesson.md:"), "{msg}");
    assert!(msg.ends_with(PROJECT_RULE), "{msg}");
}

#[test]
fn builds_on_errors_reach_validate() {
    let t = fixture_copy();
    let p = t.path().join("01-basics/02-file/lesson.md");
    let s =
        fs::read_to_string(&p)
            .unwrap()
            .replacen("+++\n", "+++\nbuilds_on = [\"99-nope\"]\n", 1);
    fs::write(&p, s).unwrap();
    let r = validate_module(t.path());
    assert!(
        r.diagnostics
            .iter()
            .any(|d| slashed(d).contains("02-file/lesson.md:2:") && d.message.contains("99-nope")),
        "{:?}",
        r.diagnostics
    );
}

// ---- lesson images ----

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest-of-png";

/// The fixture with `assets/` holding good and bad files, and the hello
/// lesson's Concept followed by `extra`. Returns the line `extra` starts on.
fn image_fixture(extra: &str) -> (tempfile::TempDir, usize) {
    let t = fixture_copy();
    let assets = t.path().join("assets");
    fs::create_dir_all(&assets).unwrap();
    fs::write(assets.join("dog.png"), PNG).unwrap();
    fs::write(assets.join("cat.jpeg"), b"\xff\xd8\xff\xdbjpeg").unwrap();
    fs::write(assets.join("owl.webp"), b"RIFF\0\0\0\0WEBPVP8 ").unwrap();
    fs::write(assets.join("evil.svg"), "<svg/>").unwrap();
    fs::write(assets.join("fake.png"), "text, not a picture").unwrap();
    fs::write(assets.join("anim.gif"), "GIF89a").unwrap();
    let mut big = PNG.to_vec();
    big.resize(1024 * 1024 + 1, 0);
    fs::write(assets.join("big.png"), big).unwrap();
    let mut max = PNG.to_vec();
    max.resize(1024 * 1024, 0);
    fs::write(assets.join("max.png"), max).unwrap();
    let lesson = t.path().join("01-basics/01-hello/lesson.md");
    let anchor = "A first program traditionally greets the world.";
    let text = fs::read_to_string(&lesson).unwrap();
    let line = text.lines().position(|l| l == anchor).unwrap() + 3;
    fs::write(
        &lesson,
        text.replace(anchor, &format!("{anchor}\n\n{extra}")),
    )
    .unwrap();
    (t, line)
}

/// Diagnostics for one image line, as `lesson.md:<line>: <message>` strings.
fn image_diags(extra: &str) -> (Vec<String>, usize) {
    let (t, line) = image_fixture(extra);
    let r = validate_module(t.path());
    (r.diagnostics.iter().map(slashed).collect(), line)
}

#[test]
fn valid_images_validate_clean() {
    let (d, _) = image_diags(
        "![A dog](assets/dog.png) ![A cat](assets/cat.jpeg) ![An owl](assets/owl.webp) ![Just fits](assets/max.png)",
    );
    assert!(d.is_empty(), "{d:?}");
}

fn one_diag(extra: &str, want: &str) {
    let (d, line) = image_diags(extra);
    assert_eq!(d.len(), 1, "{extra}: {d:?}");
    assert!(
        d[0].contains(&format!("lesson.md:{line}:")),
        "{extra}: {d:?}"
    );
    assert!(d[0].contains(want), "{extra}: wanted {want:?} in {d:?}");
}

#[test]
fn image_missing_file_is_flagged() {
    one_diag("![A dog](assets/nope.png)", "assets/nope.png doesn't exist");
}

#[test]
fn image_disallowed_type_is_flagged() {
    one_diag("![A drawing](assets/evil.svg)", "PNG, WebP or JPEG");
    one_diag("![A movie](assets/anim.gif)", "PNG, WebP or JPEG");
    one_diag("![A fake](assets/fake.png)", "isn't a PNG image");
}

#[test]
fn image_extension_must_match_its_bytes() {
    let (t, line) = image_fixture("![A dog](assets/dog.jpg)");
    fs::write(t.path().join("assets/dog.jpg"), PNG).unwrap();
    let d: Vec<String> = validate_module(t.path())
        .diagnostics
        .iter()
        .map(slashed)
        .collect();
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(d[0].contains(&format!("lesson.md:{line}:")), "{d:?}");
    assert!(d[0].contains("isn't a JPEG image"), "{d:?}");
}

#[test]
fn image_oversize_is_flagged() {
    one_diag("![A huge dog](assets/big.png)", "1 MB");
}

#[test]
fn image_empty_alt_is_flagged() {
    one_diag("![](assets/dog.png)", "alt text");
    one_diag("![   ](assets/dog.png)", "alt text");
}

#[test]
fn image_outside_assets_is_flagged() {
    for md in [
        "![A dog](dog.png)",
        "![A dog](../assets/dog.png)",
        "![A dog](./assets/dog.png)",
        "![A dog](/assets/dog.png)",
        "![A dog](assets/sub/dog.png)",
        "![A dog](assets/../module.toml)",
    ] {
        one_diag(md, "assets/");
    }
}

#[test]
fn image_remote_url_is_flagged() {
    for md in [
        "![A dog](https://example.com/dog.png)",
        "![A dog](http://example.com/dog.png)",
        "![A dog](//example.com/dog.png)",
        "![A dog](data:image/png;base64,AAAA)",
    ] {
        one_diag(md, "offline");
    }
}

#[test]
fn reference_style_images_are_checked() {
    let (d, _) = image_diags("![A dog][pic]\n\n[pic]: assets/nope.png");
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(d[0].contains("doesn't exist"), "{d:?}");
}

#[test]
fn image_diagnostics_report_every_problem() {
    let (d, line) = image_diags("![](https://example.com/a.png)");
    assert_eq!(d.len(), 2, "{d:?}");
    assert!(
        d.iter().all(|x| x.contains(&format!("lesson.md:{line}:"))),
        "{d:?}"
    );
}

#[test]
fn nested_image_in_alt_text_is_flagged() {
    one_diag(
        "![A dog ![and a cat](assets/dog.png)](assets/dog.png)",
        "images can't be nested in alt text",
    );
}

// ---------- multi-answer lessons ----------

fn answers_copy() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    copy_dir(Path::new("tests/fixtures_answers/multi"), t.path());
    t
}

const ANSWERS_SOLUTION: &str = "solutions/01-bill/01-receipt/answers.toml";

#[test]
fn answers_fixture_validates_clean() {
    let r = validate_module(Path::new("tests/fixtures_answers/multi"));
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    assert_eq!(r.lessons_checked, 1);
}

#[test]
fn answers_solution_that_misses_a_required_box_fails() {
    let t = answers_copy();
    fs::write(
        t.path().join(ANSWERS_SOLUTION),
        "answers = [\"84.50\", \"priya\"]\n",
    )
    .unwrap();
    let r = validate_module(t.path());
    assert_eq!(r.diagnostics.len(), 1, "{:?}", r.diagnostics);
    let msg = slashed(&r.diagnostics[0]);
    assert!(
        msg.contains("lesson.md:6: solution fails: Table code: type an answer first"),
        "{msg}"
    );
}

#[test]
fn answers_solution_may_leave_the_stretch_box_out() {
    let t = answers_copy();
    fs::write(
        t.path().join(ANSWERS_SOLUTION),
        "answers = [\"84.50\", \"priya\", \"T12\"]\n",
    )
    .unwrap();
    assert!(validate_module(t.path()).diagnostics.is_empty());
}

#[test]
fn malformed_solution_answers_file_is_reported_at_its_own_line() {
    let t = answers_copy();
    fs::write(
        t.path().join(ANSWERS_SOLUTION),
        "# the right answers\nanswers = \"84.5\"\n",
    )
    .unwrap();
    let r = validate_module(t.path());
    assert_eq!(r.diagnostics.len(), 1, "{:?}", r.diagnostics);
    let msg = slashed(&r.diagnostics[0]);
    assert!(
        msg.contains("solutions/01-bill/01-receipt/answers.toml:2: "),
        "{msg}"
    );
    assert!(!msg.contains('\n'), "one line: {msg:?}");
    assert!(!msg.contains("lesson.md"), "{msg}");
}

#[test]
fn missing_solution_answers_file_is_named() {
    let t = answers_copy();
    fs::remove_file(t.path().join(ANSWERS_SOLUTION)).unwrap();
    fs::write(
        t.path().join("solutions/01-bill/01-receipt/answer.txt"),
        "84.5\n",
    )
    .unwrap();
    let r = validate_module(t.path());
    assert_eq!(r.diagnostics.len(), 1, "{:?}", r.diagnostics);
    let msg = slashed(&r.diagnostics[0]);
    assert!(
        msg.contains("no solutions/01-bill/01-receipt/answers.toml — an answers lesson's solution is answers = [\"…\", …], one per box"),
        "{msg}"
    );
}

#[test]
fn solution_with_more_answers_than_boxes_is_flagged() {
    let t = answers_copy();
    fs::write(
        t.path().join(ANSWERS_SOLUTION),
        "answers = [\"84.5\", \"priya\", \"T12\", \"gratuity\", \"extra\"]\n",
    )
    .unwrap();
    let r = validate_module(t.path());
    assert_eq!(r.diagnostics.len(), 1, "{:?}", r.diagnostics);
    let msg = slashed(&r.diagnostics[0]);
    assert!(
        msg.contains("answers.toml:1: 5 answers, but the lesson has 4 boxes"),
        "{msg}"
    );
}

#[test]
fn all_optional_answers_are_a_problem_and_the_starter_passes() {
    // An empty box is never a right answer, so the empty starter fails any
    // check with a required box. Only an all-optional check passes it.
    let t = answers_copy();
    let p = t.path().join("01-bill/01-receipt/lesson.md");
    let s = fs::read_to_string(&p).unwrap();
    let s = s
        .replace(
            "expected = \"Priya\"",
            "expected = \"Priya\"\noptional = true",
        )
        .replace(
            "label = \"Total bill\"",
            "label = \"Total bill\"\noptional = true",
        )
        .replace(
            "label = \"Table code\"",
            "label = \"Table code\"\noptional = true",
        );
    fs::write(&p, s).unwrap();
    let r = validate_module(t.path());
    let msgs: Vec<String> = r.diagnostics.iter().map(slashed).collect();
    assert!(
        msgs.iter()
            .any(|m| m.contains("lesson.md:6: every answer box is optional")),
        "{msgs:?}"
    );
    assert!(
        msgs.iter().any(|m| m.contains("starter already passes")),
        "{msgs:?}"
    );
}

/// Final review: file names are case-sensitive on Linux, so a reference whose
/// case differs from the real file is an error even on a case-insensitive disk.
#[test]
fn image_name_case_must_match_the_file() {
    one_diag(
        "![A dog](assets/Dog.png)",
        "assets/Dog.png doesn't match the file's name, assets/dog.png",
    );
    one_diag(
        "![A dog](assets/DOG.PNG)",
        "the file's name, assets/dog.png",
    );
}

/// A build without `local` runs no code, so it doesn't claim a code
/// lesson's solution fails: it says how many lessons it couldn't run.
#[cfg(not(feature = "local"))]
#[test]
fn no_local_build_notes_lessons_it_cannot_run() {
    let r = validate_module(Path::new("modules/shell"));
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    assert_eq!(r.notes.len(), 1, "{:?}", r.notes);
    assert!(
        r.notes[0].ends_with("lessons not run: they need the local build"),
        "{:?}",
        r.notes
    );
}

#[test]
fn checks_that_run_nothing_are_always_validated() {
    let r = validate_module(Path::new("tests/fixtures/mini"));
    assert!(r.notes.is_empty(), "{:?}", r.notes);
}

/// A module with one terminal lesson whose check needs the starter file
/// `gone.txt` deleted and `old/` removed, while `kept.txt` stays.
fn removal_module() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    let root = t.path();
    let lesson = root.join("01-a/01-tidy");
    fs::create_dir_all(lesson.join("old")).unwrap();
    fs::create_dir_all(root.join("solutions/01-a/01-tidy")).unwrap();
    fs::write(
        root.join("module.toml"),
        "id = \"rm\"\nversion = \"0.1.0\"\ntitle = \"Rm\"\nkind = \"tech\"\nsummary = \"s\"\nrequires = [\"local\"]\n",
    )
    .unwrap();
    fs::write(root.join("01-a/_chapter.md"), "# A\n").unwrap();
    fs::write(
        lesson.join("lesson.md"),
        "+++\nkey = \"tidy\"\nwork_area = \"terminal\"\neditable = [\"gone.txt\", \"kept.txt\", \"old/a.txt\"]\nproject = true\n\n[check]\ntype = \"command\"\nrun = [\"sh\", \"-c\", \"if [ -e gone.txt ] || [ -e old ] || [ ! -f kept.txt ] || [ -e .removed ]; then echo '{\\\"fail\\\": \\\"not tidy\\\"}'; fi\"]\n+++\n# Tidy\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nDo it.\n\n## Check\n\ngone.txt and old are gone.\n",
    )
    .unwrap();
    for f in ["gone.txt", "kept.txt", "old/a.txt"] {
        fs::write(lesson.join(f), "x\n").unwrap();
    }
    t
}

fn removed_file(t: &tempfile::TempDir) -> std::path::PathBuf {
    t.path().join("solutions/01-a/01-tidy/.removed")
}

#[cfg(feature = "local")]
#[test]
fn removed_list_lets_a_solution_delete_starter_files() {
    let t = removal_module();
    let r = validate_module(t.path());
    assert!(
        r.diagnostics
            .iter()
            .any(|d| d.message.starts_with("solution fails")),
        "without .removed the overlay keeps gone.txt: {:?}",
        r.diagnostics
    );
    fs::write(
        removed_file(&t),
        "# deleted by the task\ngone.txt\n\nold/\n",
    )
    .unwrap();
    let r = validate_module(t.path());
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
}

#[test]
fn removed_list_problems_are_reported_at_their_lines() {
    let t = removal_module();
    fs::write(
        removed_file(&t),
        "gone.txt\n../outside.txt\nmissing.txt\n.removed\n",
    )
    .unwrap();
    let r = validate_module(t.path());
    let got: Vec<String> = r
        .diagnostics
        .iter()
        .filter(|d| d.file.ends_with(".removed"))
        .map(slashed)
        .collect();
    assert_eq!(got.len(), 3, "{:?}", r.diagnostics);
    assert!(
        got[0].contains(".removed:2:") && got[0].contains("outside the working folder"),
        "{got:?}"
    );
    assert!(
        got[1].contains(".removed:3:") && got[1].contains("isn't in the starter"),
        "{got:?}"
    );
    assert!(
        got[2].contains(".removed:4:") && got[2].contains("can't list itself"),
        "{got:?}"
    );
    // A downloaded module gets the same static check.
    let m = trainer::module::load_module(t.path()).unwrap();
    let statics = trainer::validate::static_problems(&m);
    assert_eq!(
        statics
            .iter()
            .filter(|d| d.file.ends_with(".removed"))
            .count(),
        3,
        "{statics:?}"
    );
}

// ---- Neovim config lessons (AUTHORING §8.2) ----

const NVIMCFG: &str = "tests/fixtures_nvim/nvimcfg";

/// The fixture proves §8.2's recipe: every lesson-mode check fails on its
/// starter and passes on its solution, through a real headless Neovim.
#[cfg(feature = "local")]
#[test]
fn nvim_config_fixture_validates_with_failing_starters_and_passing_solutions() {
    let r = validate_module(Path::new(NVIMCFG));
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    assert_eq!(r.lessons_checked, 3);
    let m = trainer::module::load_module(Path::new(NVIMCFG)).unwrap();
    let keys: Vec<&str> = m.lessons().map(|l| l.key.as_str()).collect();
    assert_eq!(keys, ["opts", "plug", "proj"]);
    for l in m.lessons() {
        let starter = trainer::validate::run_against_starter(&m, l);
        assert!(!starter.passed, "{}: {starter:?}", l.key);
        assert!(
            starter.failures.iter().all(|f| !f.contains("crashed")),
            "{}: the starter should fail on its own terms: {starter:?}",
            l.key
        );
        let solved = trainer::validate::run_against_solution(&m, l).unwrap();
        assert!(solved.passed, "{}: {solved:?}", l.key);
    }
    let output = Command::new(env!("CARGO_BIN_EXE_trainer"))
        .args(["validate", NVIMCFG])
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "ok: nvimcfg — 3 lessons\n"
    );
}

/// Fail-closed (F12, F20): Neovim exits 0 even when the check script
/// errors, so the recipe ends in `cquit 3`. A check.lua that crashes must
/// fail the solution as a crash, never pass it.
#[cfg(feature = "local")]
#[test]
fn a_crashing_nvim_check_fails_the_solution() {
    let t = tempfile::tempdir().unwrap();
    copy_dir(Path::new(NVIMCFG), t.path());
    let check = t.path().join("01-config/01-opts/check.lua");
    fs::write(&check, "local x = nil\nx.y = 1\nvim.cmd(\"qall!\")\n").unwrap();
    let r = validate_module(t.path());
    let msgs: Vec<String> = r.diagnostics.iter().map(slashed).collect();
    assert_eq!(msgs.len(), 1, "{msgs:?}");
    assert!(
        msgs[0].contains("solution fails: the check script crashed"),
        "{msgs:?}"
    );
    // A missing check script is a crash too.
    fs::remove_file(&check).unwrap();
    let r = validate_module(t.path());
    let msgs: Vec<String> = r.diagnostics.iter().map(slashed).collect();
    assert!(
        msgs.len() == 1 && msgs[0].contains("solution fails: the check script crashed"),
        "{msgs:?}"
    );
}

#[cfg(not(feature = "local"))]
#[test]
fn nvim_config_fixture_is_not_run_without_the_local_build() {
    let r = validate_module(Path::new(NVIMCFG));
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    assert_eq!(r.notes, ["3 lessons not run: they need the local build"]);
}

/// The fenced block straight after the line `caption` in `section`.
fn block_after(section: &str, caption: &str) -> String {
    let mut lines = section.lines().skip_while(|l| *l != caption);
    assert!(
        lines.next().is_some(),
        "no caption {caption:?} in AUTHORING §8.2"
    );
    let mut lines = lines.skip_while(|l| l.is_empty());
    let fence = lines.next().unwrap_or_default();
    assert!(
        fence.starts_with("```"),
        "{caption:?} isn't followed by a fenced block"
    );
    let mut out = String::new();
    for l in lines.by_ref() {
        if l == "```" {
            return out;
        }
        out.push_str(l);
        out.push('\n');
    }
    panic!("{caption:?}: the fenced block is never closed");
}

/// AUTHORING §8.2's recipe is the fixture's, byte for byte, so the doc a
/// module author follows is the one `cargo test` runs.
#[test]
fn authoring_nvim_recipe_matches_the_tested_fixture() {
    let doc = fs::read_to_string("docs/AUTHORING.md").unwrap();
    let start = doc.find("\n### 8.2 ").expect("AUTHORING has §8.2");
    let end = start + doc[start..].find("\n## 9. ").expect("§9 follows §8.2");
    let section = &doc[start..end];
    let read = |p: &str| fs::read_to_string(Path::new(NVIMCFG).join(p)).unwrap();

    let helper = block_after(section, "**`_lib/nvimcheck.lua`:**");
    assert_eq!(helper, read("_lib/nvimcheck.lua"));
    let check = block_after(section, "**A lesson's `check.lua`:**");
    assert_eq!(check, read("01-config/01-opts/check.lua"));
    let lua = |p: &str| fs::read_to_string(Path::new(NVIMLUA).join(p)).unwrap();
    assert_eq!(
        block_after(section, "**An editor Lua lesson's `check.lua`:**"),
        lua("01-lua/01-print/check.lua")
    );
    let lua_check = block_after(
        section,
        "**The check, in an editor Lua lesson's `lesson.md`:**",
    );
    assert!(
        lua("01-lua/01-print/lesson.md").contains(&lua_check),
        "the editor Lua lesson doesn't hold this block:\n{lua_check}"
    );
    for (caption, lesson) in [
        (
            "**The check, in `lesson.md`:**",
            "01-config/01-opts/lesson.md",
        ),
        (
            "**A goal's check, in a project's `lesson.md`:**",
            "01-config/03-proj/lesson.md",
        ),
    ] {
        let block = block_after(section, caption);
        assert!(
            read(lesson).contains(&block),
            "{caption}: {lesson} doesn't hold this block:\n{block}"
        );
    }
}

const NVIMLUA: &str = "tests/fixtures_nvim/nvimlua";

/// §8.2's editor Lua recipe (`nvim --clean -l`, `print` on stderr) passes
/// its solution, fails its starter, and writes nothing into the home folder.
#[cfg(feature = "local")]
#[test]
fn editor_lua_fixture_validates_and_leaves_home_alone() {
    let home = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_trainer"))
        .env("HOME", home.path())
        .env_remove("XDG_STATE_HOME")
        .env_remove("XDG_DATA_HOME")
        .env_remove("XDG_CACHE_HOME")
        .env_remove("XDG_CONFIG_HOME")
        .args(["validate", NVIMLUA])
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "ok: nvimlua — 1 lessons\n",
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read_dir(home.path()).unwrap().count(), 0);
}

// ---- Downloaded modules (design §3.12) ----

/// A module `mk` whose `01-code` check writes `marker` when it runs, and
/// whose `02-say` lesson only compares an answer.
#[cfg(feature = "local")]
fn marker_module(root: &Path, marker: &Path) {
    let code = root.join("01-a/01-code");
    let say = root.join("01-a/02-say");
    for d in [&code, &say] {
        fs::create_dir_all(d).unwrap();
    }
    fs::create_dir_all(root.join("solutions/01-a/01-code")).unwrap();
    fs::create_dir_all(root.join("solutions/01-a/02-say")).unwrap();
    fs::write(
        root.join("module.toml"),
        "id = \"mk\"\nversion = \"0.1.0\"\ntitle = \"Mk\"\nkind = \"tech\"\nsummary = \"s\"\n",
    )
    .unwrap();
    fs::write(root.join("01-a/_chapter.md"), "# A\n").unwrap();
    let body =
        "# X\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nDo it.\n\n## Check\n\nok.\n";
    fs::write(
        code.join("lesson.md"),
        format!(
            "+++\nkey = \"code\"\nwork_area = \"terminal\"\n\n[check]\ntype = \"command\"\nrun = [\"sh\", \"-c\", \"echo ran >> '{}'; test -f ok.txt\"]\n+++\n{body}",
            marker.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    fs::write(root.join("solutions/01-a/01-code/ok.txt"), "x\n").unwrap();
    fs::write(
        say.join("lesson.md"),
        format!("+++\nkey = \"say\"\nwork_area = \"answer\"\nproject = true\n\n[check]\ntype = \"answer\"\nexpected = \"hi\"\n+++\n{body}"),
    )
    .unwrap();
    fs::write(root.join("solutions/01-a/02-say/answer.txt"), "hi\n").unwrap();
}

/// `validate` treats a download as `trainer check` does: its code-running
/// checks are code from elsewhere, so they never run, and say why. The
/// static checks and the checks that run nothing still do.
#[cfg(feature = "local")]
#[test]
fn a_downloaded_module_s_code_is_never_run_by_validate() {
    let data = tempfile::tempdir().unwrap();
    let marker = data.path().join("marker");
    let dl = data.path().join("modules/mk@0.1.0");
    marker_module(&dl, &marker);

    let r = validate_module(&dl);
    assert!(!marker.exists(), "validate ran a downloaded module's check");
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    assert_eq!(r.lessons_checked, 2);
    let why = r.refused.expect("the refusal is reported");
    assert!(why.starts_with("1 lesson's check not run: "), "{why}");
    assert!(
        why.contains("was downloaded from a server") && why.contains("trust the module first"),
        "{why}"
    );
    // The answer lesson still ran: a broken solution is still found.
    fs::write(dl.join("solutions/01-a/02-say/answer.txt"), "no\n").unwrap();
    let r = validate_module(&dl);
    assert!(
        r.diagnostics
            .iter()
            .any(|d| d.message.starts_with("solution fails")),
        "{:?}",
        r.diagnostics
    );

    // The CLI refuses as `trainer check` does: exit 2, the reason on stderr.
    fs::write(dl.join("solutions/01-a/02-say/answer.txt"), "hi\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_trainer"))
        .arg("validate")
        .arg(&dl)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("was downloaded from a server"), "{stderr}");
    assert!(!String::from_utf8_lossy(&out.stdout).contains("ok:"));
    assert!(!marker.exists(), "the CLI ran a downloaded module's check");
    assert!(!data.path().join("progress.db").exists());

    // The same module in an author's folder runs as before.
    let author = tempfile::tempdir().unwrap();
    marker_module(author.path(), &marker);
    let r = validate_module(author.path());
    assert!(
        r.diagnostics.is_empty() && r.refused.is_none(),
        "{:?}",
        r.diagnostics
    );
    assert!(marker.exists(), "an author's module runs its checks");
}

/// A starter that goes through a symbolic link (here its folder `config`)
/// could copy any file on the computer into a working copy: `validate`
/// reports it, and the app refuses to make the working copy.
#[cfg(unix)]
#[test]
fn a_starter_through_a_symbolic_link_is_refused() {
    let t = fixture_copy();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("secret.txt"), "private\n").unwrap();
    let lesson = t.path().join("01-basics/02-file");
    std::os::unix::fs::symlink(outside.path(), lesson.join("config")).unwrap();
    edit(
        &lesson.join("lesson.md"),
        "editable = [\"notes.txt\"]",
        "editable = [\"notes.txt\", \"config/secret.txt\"]",
    );

    let r = validate_module(t.path());
    assert!(
        r.diagnostics.iter().any(|d| d.message
            == "editable file \"config/secret.txt\" goes through a symbolic link: a starter must be a plain file in the lesson folder"),
        "{:?}",
        r.diagnostics
    );
    let m = trainer::module::load_module(t.path()).unwrap();
    assert!(
        trainer::validate::static_problems(&m)
            .iter()
            .any(|d| d.message.contains("goes through a symbolic link")),
        "a download gets the same static check"
    );

    let data = tempfile::tempdir().unwrap();
    let ws = trainer::workspace::Workspace::new(data.path());
    let l = m.lesson("02-file").unwrap();
    for _ in 0..2 {
        let e = ws.ensure("u1", &m, l).unwrap_err();
        assert!(e.to_string().contains("symbolic link"), "{e}");
    }
    let dir = ws.dir("u1", &m, l).unwrap();
    assert!(!dir.exists(), "a working copy was left behind");
    assert!(find_named(data.path(), "secret.txt").is_empty());
}

#[cfg(unix)]
fn find_named(dir: &Path, name: &str) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            found.extend(find_named(&p, name));
        } else if e.file_name() == name {
            found.push(p);
        }
    }
    found
}

/// Plan 2c: a `python` check's script and a seed stay inside the module and
/// outside `solutions/`, and a `[run]` table declares exactly one form; each
/// break is reported at its line.
#[test]
fn validate_rejects_bad_python_and_run_specs() {
    let check = "[check]\ntype = \"file_equals\"\nfile = \"notes.txt\"\nexpected = \"done\\n\"\n";
    let cases = [
        (
            "[check]\ntype = \"python\"\nscript = \"../../../outside.py\"\n",
            8,
            "script ../../../outside.py is outside the module folder",
        ),
        (
            "[check]\ntype = \"python\"\nscript = \"../../solutions/01-basics/02-file/check.py\"\n",
            8,
            "script ../../solutions/01-basics/02-file/check.py is in the module's solutions folder",
        ),
        (
            "[check]\ntype = \"python\"\nscript = \"../../Solutions/01-basics/02-file/check.py\"\n",
            8,
            "script ../../Solutions/01-basics/02-file/check.py is in the module's solutions folder",
        ),
        (
            "[check]\ntype = \"python\"\nscript = \"../../SOLUTIONS/x.py\"\n",
            8,
            "script ../../SOLUTIONS/x.py is in the module's solutions folder",
        ),
        (
            "[check]\ntype = \"python\"\nscript = \"\"\n",
            6,
            "a python check needs a `script`: the check file, relative to the lesson folder",
        ),
        (
            "[check]\ntype = \"criteria\"\n\n[[check.items]]\nname = \"a\"\n[check.items.check]\ntype = \"sql_rows\"\nseed = \"../../../x.sql\"\nquery = \"q.sql\"\nexpected = [[1]]\n",
            13,
            "seed ../../../x.sql is outside the module folder",
        ),
    ];
    for (new_check, line, message) in cases {
        let t = fixture_copy();
        let p = t.path().join("01-basics/02-file/lesson.md");
        edit(&p, check, new_check);
        let r = validate_module(t.path());
        assert!(
            r.diagnostics
                .iter()
                .any(|d| d.line == Some(line) && d.message == message),
            "{message}: {:?}",
            r.diagnostics
        );
    }
    let runs = [
        (
            "[run]\ncmd = [\"cat\", \"notes.txt\"]\npython = \"main.py\"\n",
            13,
            "`[run]` takes only one of `cmd`, `python` and `sql`",
        ),
        (
            "[run]\nsql = \"q.sql\"\n",
            12,
            "`[run] sql` needs a `seed`: the SQL file loaded first, relative to the lesson folder",
        ),
        (
            "[run]\nsql = \"q.sql\"\nseed = \"../../solutions/s.sql\"\n",
            13,
            "seed ../../solutions/s.sql is in the module's solutions folder",
        ),
        (
            "[run]\ntimeout_secs = 5\n",
            11,
            "`[run]` needs one of `cmd`, `python` or `sql`",
        ),
        (
            "[run]\npython = \"main.py\"\necho = true\n",
            13,
            "`[run] echo` is only for `sql`",
        ),
    ];
    for (new_run, line, message) in runs {
        let t = fixture_copy();
        let p = t.path().join("01-basics/02-file/lesson.md");
        edit(&p, "[run]\ncmd = [\"cat\", \"notes.txt\"]\n", new_run);
        let r = validate_module(t.path());
        assert!(
            r.diagnostics
                .iter()
                .any(|d| d.line == Some(line) && d.message == message),
            "{message}: {:?}",
            r.diagnostics
        );
    }
}

/// R4 (decision D3): every `sql_rows` expected cell must be a value the
/// check can compare, with or without `columns`, also inside criteria;
/// each refusal names the cell (1-based) at the check's line.
#[test]
fn validate_refuses_bad_expected_cells() {
    let check = "[check]\ntype = \"file_equals\"\nfile = \"notes.txt\"\nexpected = \"done\\n\"\n";
    let forms =
        r#"write a number, a string, "NULL", {text = "…"}, {null = true} or {blob = "hex"}"#;
    let want = [
        "sql_rows expected row 1, column 2: true is a TOML boolean, which isn't a SQL value: write 1 or 0, or the text as \"true\"".to_string(),
        "sql_rows expected row 2, column 1: {blob = \"abc\"} isn't hex bytes: write an even number of hex digits, such as {blob = \"00ff\"}".to_string(),
        "sql_rows expected row 2, column 2: {text = …} takes a string, such as {text = \"NULL\"}: quote the value".to_string(),
        format!("sql_rows expected row 3, column 1: a value takes one of text, null or blob, not null and text: {forms}"),
        format!("sql_rows expected row 3, column 2: a datetime isn't a SQL value: {forms}"),
    ];
    let cells = "expected = [[1, true], [{blob = \"abc\"}, {text = 1}], [{text = \"a\", null = true}, 1979-05-27T07:32:00Z]]\n";
    let top = format!(
        "[check]\ntype = \"sql_rows\"\nseed = \"../../seed.sql\"\nquery = \"notes.txt\"\n{cells}"
    );
    let nested = format!(
        "[check]\ntype = \"criteria\"\n\n[[check.items]]\nname = \"a\"\n[check.items.check]\ntype = \"sql_rows\"\nseed = \"../../seed.sql\"\nquery = \"notes.txt\"\ncolumns = [\"a\", \"b\"]\n{cells}"
    );
    for (new_check, line) in [(top, 6), (nested, 6)] {
        let t = fixture_copy();
        fs::write(t.path().join("seed.sql"), "CREATE TABLE t(a);\n").unwrap();
        let p = t.path().join("01-basics/02-file/lesson.md");
        edit(&p, check, &new_check);
        let r = validate_module(t.path());
        let got: Vec<_> = r
            .diagnostics
            .iter()
            .filter(|d| d.message.starts_with("sql_rows expected"))
            .collect();
        assert_eq!(
            got.iter().map(|d| d.message.clone()).collect::<Vec<_>>(),
            want,
            "{new_check}"
        );
        assert!(got.iter().all(|d| d.line == Some(line)), "{got:?}");
    }
    // The good forms are accepted.
    let t = fixture_copy();
    fs::write(t.path().join("seed.sql"), "CREATE TABLE t(a);\n").unwrap();
    let p = t.path().join("01-basics/02-file/lesson.md");
    edit(
        &p,
        check,
        "[check]\ntype = \"sql_rows\"\nseed = \"../../seed.sql\"\nquery = \"notes.txt\"\nexpected = [[\"NULL\", {text = \"NULL\"}, {null = true}, {blob = \"00FF\"}, {blob = \"\"}, 2, 2.5, \"x\"]]\n",
    );
    let r = validate_module(t.path());
    assert!(
        !r.diagnostics
            .iter()
            .any(|d| d.message.starts_with("sql_rows expected")),
        "{:?}",
        r.diagnostics
    );
}
