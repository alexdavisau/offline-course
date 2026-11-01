//! Validator rules for setup lessons (Plan 10 Task 7, design section 3.4):
//! the `tool` check, the OS blocks in a lesson body and `needs_setup`.
//! Each fixture breaks one rule and must produce its problem.

use std::fs;
use std::path::Path;

use trainer::validate::validate_module;

const TOOL: &str = "type = \"tool\"\nname = \"Neovim\"\ncommand = [\"nvim\", \"--version\"]\nversion = 'NVIM v(\\d+\\.\\d+\\.\\d+)'\nmin_version = \"0.10\"";
const SECTIONS: &str =
    "## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nT.\n\n## Check\n\nChecked.\n";
const ALL_OS: &str = "<!-- os: windows -->\nwinget install Neovim.Neovim\n<!-- /os -->\n\n\
<!-- os: macos -->\nbrew install neovim\n<!-- /os -->\n\n\
<!-- os: linux-other -->\nSee your distribution's docs.\n<!-- /os -->\n";

/// A module with a setup lesson (`check` its `[check]` table, `body` the
/// text above its sections, `answer` its sample output) and a later lesson
/// with `front` extra front matter.
fn module(check: &str, body: &str, answer: &str, front: &str) -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let r = root.path();
    let ch = r.join("01-ch");
    fs::create_dir_all(ch.join("01-get-set-up")).unwrap();
    fs::create_dir_all(ch.join("02-next")).unwrap();
    fs::write(
        r.join("module.toml"),
        "id = \"setup\"\nversion = \"0.1.0\"\ntitle = \"Setup\"\nkind = \"tech\"\n",
    )
    .unwrap();
    fs::write(ch.join("_chapter.md"), "# Ch\n").unwrap();
    fs::write(
        ch.join("01-get-set-up/lesson.md"),
        format!(
            "+++\nkey = \"get-set-up\"\nwork_area = \"answer\"\n\n[check]\n{check}\n+++\n# Get set up\n\n{body}\n{SECTIONS}"
        ),
    )
    .unwrap();
    fs::write(
        ch.join("02-next/lesson.md"),
        format!(
            "+++\nkey = \"next\"\nwork_area = \"answer\"\nproject = true\n{front}\n\n[check]\ntype = \"answer\"\nexpected = \"x\"\n+++\n# Next\n\n{SECTIONS}"
        ),
    )
    .unwrap();
    for (lesson, text) in [("01-get-set-up", answer), ("02-next", "x")] {
        let sol = r.join("solutions/01-ch").join(lesson);
        fs::create_dir_all(&sol).unwrap();
        fs::write(sol.join("answer.txt"), text).unwrap();
    }
    root
}

fn problems(root: &Path) -> Vec<String> {
    validate_module(root)
        .diagnostics
        .iter()
        .map(|d| d.to_string())
        .collect()
}

/// `root` validates with a problem containing `want`. A broken `tool`
/// field also fails the sample output, so that may come too.
fn has_problem(root: &Path, want: &str) {
    let p = problems(root);
    assert!(
        p.iter().any(|p| p.contains(want)),
        "want a problem with {want:?}, got {p:#?}"
    );
    assert!(
        p.iter()
            .all(|p| p.contains(want) || p.contains("solution fails")),
        "only {want:?} (and its solution failing), got {p:#?}"
    );
}

/// `root` validates with exactly one problem, containing `want`.
fn one_problem(root: &Path, want: &str) {
    let p = problems(root);
    assert_eq!(p.len(), 1, "want one problem with {want:?}, got {p:#?}");
    assert!(p[0].contains(want), "want {want:?} in {:?}", p[0]);
}

const OK_ANSWER: &str = "NVIM v0.11.2\nBuild type: Release\n";

#[test]
fn a_good_setup_module_is_clean() {
    let m = module(TOOL, ALL_OS, OK_ANSWER, "needs_setup = \"get-set-up\"");
    let p = problems(m.path());
    assert!(p.is_empty(), "{p:#?}");
    // Every Linux name in place of linux-other is clean too.
    let linux = "<!-- os: windows -->\nW.\n<!-- /os -->\n<!-- os: macos -->\nM.\n<!-- /os -->\n\
<!-- os: linux-apt -->\nA.\n<!-- /os -->\n<!-- os: linux-dnf -->\nD.\n<!-- /os -->\n\
<!-- os: linux-pacman -->\nP.\n<!-- /os -->\n";
    let m = module(TOOL, linux, OK_ANSWER, "");
    let p = problems(m.path());
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn tool_display_per_os_family() {
    // Plan 10 Task 9 fix round 1: what the learner types on one OS family.
    let check = format!(
        "{TOOL}\ndisplay = {{ windows = \"nvim.exe --version\", linux = \"nvim --version\" }}"
    );
    let m = module(&check, ALL_OS, OK_ANSWER, "");
    let p = problems(m.path());
    assert!(p.is_empty(), "{p:#?}");
    let check = format!("{TOOL}\ndisplay = {{ win = \"nvim.exe --version\" }}");
    let m = module(&check, ALL_OS, OK_ANSWER, "");
    one_problem(m.path(), "isn't an OS family");
    let check = format!("{TOOL}\ndisplay = {{ macos = \"\" }}");
    let m = module(&check, ALL_OS, OK_ANSWER, "");
    one_problem(m.path(), "is empty");
}

#[test]
fn tool_missing_a_field() {
    let check = TOOL.replace("min_version = \"0.10\"", "");
    let m = module(&check, "", OK_ANSWER, "");
    one_problem(m.path(), "min_version");
}

#[test]
fn tool_empty_command() {
    let check = TOOL.replace("[\"nvim\", \"--version\"]", "[]");
    let m = module(&check, "", OK_ANSWER, "");
    one_problem(m.path(), "a tool check needs a `command`");
}

#[test]
fn tool_version_without_one_group() {
    let check = TOOL.replace("'NVIM v(\\d+\\.\\d+\\.\\d+)'", "'NVIM v\\d+\\.\\d+'");
    let m = module(&check, "", OK_ANSWER, "");
    has_problem(m.path(), "exactly one capture group");
    let check = TOOL.replace(
        "'NVIM v(\\d+\\.\\d+\\.\\d+)'",
        "'(NVIM) v(\\d+\\.\\d+\\.\\d+)'",
    );
    let m = module(&check, "", OK_ANSWER, "");
    has_problem(m.path(), "exactly one capture group");
}

#[test]
fn tool_version_that_does_not_compile() {
    let check = TOOL.replace("'NVIM v(\\d+\\.\\d+\\.\\d+)'", "'NVIM v(\\d+'");
    let m = module(&check, "", OK_ANSWER, "");
    has_problem(m.path(), "doesn't compile");
}

#[test]
fn tool_min_version_not_dotted() {
    let check = TOOL.replace("\"0.10\"", "\"ten\"");
    let m = module(&check, "", OK_ANSWER, "");
    has_problem(m.path(), "min_version");
}

#[test]
fn tool_sample_output_must_pass() {
    let m = module(TOOL, "", "NVIM v0.9.5\n", "");
    one_problem(
        m.path(),
        "solution fails: found Neovim 0.9.5; this course needs 0.10 or later",
    );
}

#[test]
fn tool_needs_an_answer_work_area() {
    let m = module(TOOL, "", OK_ANSWER, "");
    let lesson = m.path().join("01-ch/01-get-set-up/lesson.md");
    let text = fs::read_to_string(&lesson).unwrap();
    fs::write(
        &lesson,
        text.replace("work_area = \"answer\"", "work_area = \"editor\""),
    )
    .unwrap();
    let p = problems(m.path());
    assert!(
        p.iter()
            .any(|p| p.contains("a tool check needs work_area = \"answer\"")),
        "{p:#?}"
    );
}

#[test]
fn os_blocks_must_cover_every_os() {
    // No macOS block.
    let body =
        "<!-- os: windows -->\nW.\n<!-- /os -->\n<!-- os: linux-other -->\nL.\n<!-- /os -->\n";
    let m = module(TOOL, body, OK_ANSWER, "");
    one_problem(m.path(), "macos");
    // Some Linux names but neither all three nor linux-other.
    let body = "<!-- os: windows -->\nW.\n<!-- /os -->\n<!-- os: macos -->\nM.\n<!-- /os -->\n\
<!-- os: linux-apt -->\nA.\n<!-- /os -->\n";
    let m = module(TOOL, body, OK_ANSWER, "");
    one_problem(m.path(), "linux-other");
}

#[test]
fn os_block_with_a_heading() {
    let body = ALL_OS.replace("brew install neovim", "### On a Mac\n\nbrew install neovim");
    let m = module(TOOL, &body, OK_ANSWER, "");
    one_problem(m.path(), "heading inside an OS block");
}

#[test]
fn os_block_nested() {
    let body = ALL_OS.replace(
        "brew install neovim",
        "<!-- os: windows -->\nx\n<!-- /os -->\nbrew install neovim",
    );
    let m = module(TOOL, &body, OK_ANSWER, "");
    let p = problems(m.path());
    assert!(
        p.iter().any(|p| p.contains("nested")),
        "want a nested-block problem, got {p:#?}"
    );
}

#[test]
fn os_block_unclosed() {
    let body = format!("{ALL_OS}\n<!-- os: windows -->\nmore\n");
    let m = module(TOOL, &body, OK_ANSWER, "");
    one_problem(m.path(), "isn't closed");
}

#[test]
fn os_block_unknown_name() {
    let body = format!("{ALL_OS}\n<!-- os: freebsd -->\npkg install neovim\n<!-- /os -->\n");
    let m = module(TOOL, &body, OK_ANSWER, "");
    one_problem(m.path(), "freebsd");
}

#[test]
fn os_block_close_without_open() {
    let body = format!("{ALL_OS}\nstray\n<!-- /os -->\n");
    let m = module(TOOL, &body, OK_ANSWER, "");
    one_problem(m.path(), "no open block");
}

#[test]
fn os_markers_inside_a_code_fence_are_text() {
    let body = "```\n<!-- os: freebsd -->\n```\n";
    let m = module(TOOL, body, OK_ANSWER, "");
    let p = problems(m.path());
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn needs_setup_names_a_missing_key() {
    let m = module(TOOL, "", OK_ANSWER, "needs_setup = \"get-ready\"");
    one_problem(m.path(), "`needs_setup` names \"get-ready\"");
}

#[test]
fn os_markers_indented_four_spaces_are_code() {
    // An indented code block that shows the markers is text, not a block.
    let body =
        "Write it like this:\n\n    <!-- os: freebsd -->\n    steps\n    <!-- /os -->\n\nDone.\n";
    let m = module(TOOL, body, OK_ANSWER, "");
    let p = problems(m.path());
    assert!(p.is_empty(), "{p:#?}");
    // Up to three spaces is still a marker.
    let body = "   <!-- os: freebsd -->\nx\n   <!-- /os -->\n";
    let m = module(TOOL, body, OK_ANSWER, "");
    let p = problems(m.path());
    assert!(p.iter().any(|p| p.contains("freebsd")), "{p:#?}");
}
