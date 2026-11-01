use std::fs;
use std::path::Path;
use trainer::module::{load_module, load_modules};
use trainer::nvim::NvimConfig;

/// A diagnostic as text with `/` between folders on every OS, so the
/// expected `01-basics/02-file/lesson.md:3:` matches a Windows path too.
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
    let tmp = tempfile::tempdir().unwrap();
    copy_dir(Path::new("tests/fixtures/mini"), tmp.path());
    tmp
}

#[test]
fn loads_fixture() {
    let m = load_module(Path::new("tests/fixtures/mini")).unwrap();
    assert_eq!(m.id, "mini");
    assert_eq!(m.chapters[0].title, "Basics");
    assert_eq!(
        m.lessons().map(|l| l.key.as_str()).collect::<Vec<_>>(),
        ["01-hello", "02-file"]
    );
    assert_eq!(m.lesson_id(m.lesson("01-hello").unwrap()), "mini/01-hello");
    let l = m.lesson("02-file").unwrap();
    assert_eq!(l.editable, ["notes.txt"]);
    assert_eq!(l.revision, 1);
    assert_eq!(l.check_line, 6);
    assert_eq!(l.title, "Edit a file");
}

#[test]
fn missing_required_headings_reported_with_file() {
    for h in ["## Concept", "## Example", "## Try it", "## Check"] {
        let tmp = fixture_copy();
        let p = tmp.path().join("01-basics/01-hello/lesson.md");
        let s = fs::read_to_string(&p).unwrap().replace(h, "## Other");
        fs::write(&p, s).unwrap();
        let errs = load_module(tmp.path()).unwrap_err();
        let want = format!("missing `{h}` heading");
        assert!(
            errs.iter()
                .any(|d| slashed(d).contains("01-hello/lesson.md:") && d.message == want),
            "{h}: {errs:?}"
        );
    }
}

#[test]
fn hint_heading_is_optional() {
    let tmp = fixture_copy();
    let p = tmp.path().join("01-basics/01-hello/lesson.md");
    let s = fs::read_to_string(&p).unwrap();
    let cut = s.replace("## Hint\n\nIt's a greeting.\n\n", "");
    assert_ne!(s, cut);
    fs::write(&p, cut).unwrap();
    load_module(tmp.path()).unwrap();
}

#[test]
fn old_assignment_heading_is_not_enough() {
    let tmp = fixture_copy();
    let p = tmp.path().join("01-basics/01-hello/lesson.md");
    fs::write(
        &p,
        "+++\nwork_area = \"answer\"\n\n[check]\ntype = \"answer\"\nexpected = \"hello\"\n+++\n# T\n\n## Assignment\n\nDo it.\n\n## Check\n\nok.\n",
    )
    .unwrap();
    let errs = load_module(tmp.path()).unwrap_err();
    assert!(
        errs.iter()
            .any(|d| d.message == "missing `## Concept` heading"),
        "{errs:?}"
    );
}

#[test]
fn bad_toml_reports_line() {
    let tmp = fixture_copy();
    let p = tmp.path().join("01-basics/01-hello/lesson.md");
    let s = fs::read_to_string(&p)
        .unwrap()
        .replace("work_area = \"answer\"", "work_area = ");
    fs::write(&p, s).unwrap();
    let errs = load_module(tmp.path()).unwrap_err();
    assert!(errs.iter().any(|d| d.line == Some(2)), "{errs:?}");
}

#[test]
fn duplicate_keys_reported() {
    let tmp = fixture_copy();
    let p = tmp.path().join("01-basics/02-file/lesson.md");
    let s = fs::read_to_string(&p).unwrap().replace(
        "work_area = \"editor\"",
        "key = \"01-hello\"\nwork_area = \"editor\"",
    );
    fs::write(&p, s).unwrap();
    let errs = load_module(tmp.path()).unwrap_err();
    assert!(errs.iter().any(|d| d.message.contains("duplicate")));
}

#[test]
fn broken_lesson_does_not_hide_module() {
    let tmp = tempfile::tempdir().unwrap();
    copy_dir(Path::new("tests/fixtures/mini"), &tmp.path().join("mini"));
    copy_dir(Path::new("tests/fixtures/mini"), &tmp.path().join("other"));
    let p = tmp.path().join("other/01-basics/01-hello/lesson.md");
    fs::write(&p, "no front matter\n").unwrap();
    let (mods, diags) = load_modules(tmp.path());
    assert_eq!(mods.len(), 1);
    assert_eq!(mods[0].id, "mini");
    assert!(!diags.is_empty());
}

#[test]
fn underscore_and_solutions_dirs_are_not_chapters() {
    let m = load_module(Path::new("tests/fixtures/mini")).unwrap();
    assert_eq!(m.chapters.len(), 1);
    assert_eq!(m.chapters[0].dir, "01-basics");
}

#[test]
fn dir_without_manifest_is_reported() {
    let tmp = tempfile::tempdir().unwrap();
    copy_dir(Path::new("tests/fixtures/mini"), &tmp.path().join("mini"));
    fs::create_dir_all(tmp.path().join("typo")).unwrap();
    fs::write(tmp.path().join("typo/module.tmol"), "id = \"x\"\n").unwrap();
    let (mods, diags) = load_modules(tmp.path());
    assert_eq!(mods.len(), 1);
    assert!(diags
        .iter()
        .any(|d| d.file.starts_with(tmp.path().join("typo")) && d.message.contains("module.toml")));
}

#[test]
fn editable_escape_rejected() {
    // On Windows `/etc/x` is rooted, not absolute, and `C:x` is drive-relative:
    // both would leave the lesson folder once joined to it.
    let mut bads = vec!["../x", "/etc/x"];
    if cfg!(windows) {
        bads.push("C:x");
    }
    for bad in bads {
        let tmp = fixture_copy();
        let p = tmp.path().join("01-basics/02-file/lesson.md");
        let s = fs::read_to_string(&p)
            .unwrap()
            .replace("[\"notes.txt\"]", &format!("[\"{bad}\"]"));
        fs::write(&p, s).unwrap();
        let errs = load_module(tmp.path()).unwrap_err();
        assert!(
            errs.iter().any(|d| slashed(d).contains("lesson.md:3:")
                && d.message.contains("must be a plain path")),
            "{bad}: {errs:?}"
        );
    }
}

#[test]
fn bad_lesson_key_reported() {
    for bad in ["has space", "dot.dot", "a/b", ""] {
        let tmp = fixture_copy();
        let p = tmp.path().join("01-basics/02-file/lesson.md");
        let s = fs::read_to_string(&p).unwrap().replacen(
            "+++\n",
            &format!("+++\nkey = \"{bad}\"\n"),
            1,
        );
        fs::write(&p, s).unwrap();
        let errs = load_module(tmp.path()).unwrap_err();
        assert!(
            errs.iter()
                .any(|d| slashed(d).contains("lesson.md:2:") && d.message.contains("lesson key")),
            "{bad:?}: {errs:?}"
        );
    }
}

#[test]
fn bad_module_id_reported() {
    for bad in ["has space", "../up", "a.b", ""] {
        let tmp = fixture_copy();
        let p = tmp.path().join("module.toml");
        let s = fs::read_to_string(&p)
            .unwrap()
            .replace("id = \"mini\"", &format!("id = \"{bad}\""));
        fs::write(&p, s).unwrap();
        let errs = load_module(tmp.path()).unwrap_err();
        assert!(
            errs.iter()
                .any(|d| slashed(d).contains("module.toml:1:") && d.message.contains("module id")),
            "{bad:?}: {errs:?}"
        );
    }
}

#[test]
fn duplicate_module_ids_reported() {
    let tmp = tempfile::tempdir().unwrap();
    copy_dir(Path::new("tests/fixtures/mini"), &tmp.path().join("a"));
    copy_dir(Path::new("tests/fixtures/mini"), &tmp.path().join("b"));
    let (mods, diags) = load_modules(tmp.path());
    assert!(mods.is_empty(), "no folder silently wins");
    assert!(
        diags
            .iter()
            .any(|d| d.file.starts_with(tmp.path().join("b"))
                && d.message.contains("duplicate module id `mini`")),
        "{diags:?}"
    );
}

#[test]
fn run_table_parsed() {
    let m = load_module(Path::new("tests/fixtures/mini")).unwrap();
    let run = m.lesson("02-file").unwrap().run.as_ref().expect("run");
    assert_eq!(
        run.cmd.as_deref(),
        Some(&["cat".to_string(), "notes.txt".to_string()][..])
    );
    assert_eq!(run.timeout_secs, 5);
    assert!(m.lesson("01-hello").unwrap().run.is_none());
}

#[test]
fn empty_run_cmd_reported_with_line() {
    let tmp = fixture_copy();
    let p = tmp.path().join("01-basics/02-file/lesson.md");
    let s = fs::read_to_string(&p)
        .unwrap()
        .replace("cmd = [\"cat\", \"notes.txt\"]", "cmd = []");
    fs::write(&p, s).unwrap();
    let errs = load_module(tmp.path()).unwrap_err();
    assert!(
        errs.iter()
            .any(|d| slashed(d).contains("02-file/lesson.md:12:") && d.message.contains("cmd")),
        "{errs:?}"
    );
}

fn neovim_lesson(extra: &str) -> tempfile::TempDir {
    let tmp = fixture_copy();
    let p = tmp.path().join("01-basics/02-file/lesson.md");
    let s = fs::read_to_string(&p)
        .unwrap()
        .replace(
            "work_area = \"editor\"",
            &format!("work_area = \"neovim\"\n{extra}"),
        )
        .replace("\n[run]\ncmd = [\"cat\", \"notes.txt\"]\n", "\n");
    fs::write(&p, s).unwrap();
    tmp
}

#[test]
fn nvim_config_clean_is_accepted() {
    for extra in ["", "nvim_config = \"clean\""] {
        let m = load_module(neovim_lesson(extra).path()).unwrap();
        assert_eq!(m.lesson("02-file").unwrap().nvim_config, NvimConfig::Clean);
    }
}

#[test]
fn nvim_config_lesson_loads_on_a_neovim_lesson() {
    let m = load_module(neovim_lesson("nvim_config = \"lesson\"").path()).unwrap();
    assert_eq!(m.lesson("02-file").unwrap().nvim_config, NvimConfig::Lesson);
}

/// Replaces the old `nvim_config_other_values_are_not_supported_yet`:
/// "lesson" is accepted now, and anything else names both values.
#[test]
fn nvim_config_must_be_clean_or_lesson() {
    let tmp = neovim_lesson("nvim_config = \"mine\"");
    let errs = load_module(tmp.path()).unwrap_err();
    assert!(
        errs.iter()
            .any(|d| slashed(d).contains("02-file/lesson.md:3:")
                && d.message
                    .contains("nvim_config must be \"clean\" or \"lesson\"")),
        "{errs:?}"
    );
}

#[test]
fn nvim_config_is_only_for_neovim_lessons() {
    let tmp = fixture_copy();
    let p = tmp.path().join("01-basics/02-file/lesson.md");
    let s = fs::read_to_string(&p).unwrap().replace(
        "work_area = \"editor\"",
        "work_area = \"editor\"\nnvim_config = \"lesson\"",
    );
    fs::write(&p, s).unwrap();
    let errs = load_module(tmp.path()).unwrap_err();
    assert!(
        errs.iter()
            .any(|d| slashed(d).contains("02-file/lesson.md:3:")
                && d.message.contains("nvim_config is only for neovim lessons")),
        "{errs:?}"
    );
}

#[test]
fn run_table_needs_an_editor_lesson() {
    let tmp = fixture_copy();
    let p = tmp.path().join("01-basics/01-hello/lesson.md");
    let s = fs::read_to_string(&p).unwrap().replacen(
        "+++\n#",
        "\n[run]\ncmd = [\"echo\", \"hi\"]\n+++\n#",
        1,
    );
    fs::write(&p, s).unwrap();
    let errs = load_module(tmp.path()).unwrap_err();
    assert!(
        errs.iter()
            .any(|d| slashed(d).contains("01-hello/lesson.md:")
                && d.message.contains("[run]")
                && d.message.contains("editor")),
        "{errs:?}"
    );
}

#[test]
fn project_flag_defaults_to_false() {
    let m = load_module(Path::new("tests/fixtures/mini")).unwrap();
    assert!(!m.lesson("01-hello").unwrap().project);
    assert!(m.lesson("02-file").unwrap().project);
}

#[test]
fn project_flag_must_be_a_bool() {
    let tmp = fixture_copy();
    let p = tmp.path().join("01-basics/02-file/lesson.md");
    let s = fs::read_to_string(&p)
        .unwrap()
        .replace("project = true", "project = \"yes\"");
    fs::write(&p, s).unwrap();
    let errs = load_module(tmp.path()).unwrap_err();
    assert!(
        errs.iter()
            .any(|d| slashed(d).contains("02-file/lesson.md:4:")),
        "{errs:?}"
    );
}

/// The project rule belongs to `validate`, not the loader: a chapter being
/// written (or reloaded by --watch) still loads before its project exists.
#[test]
fn loading_does_not_require_a_project() {
    let tmp = fixture_copy();
    let p = tmp.path().join("01-basics/02-file/lesson.md");
    let s = fs::read_to_string(&p)
        .unwrap()
        .replace("project = true\n", "");
    fs::write(&p, s).unwrap();
    let m = load_module(tmp.path()).unwrap();
    assert!(!m.lesson("02-file").unwrap().project);
}

#[test]
fn module_glyph_and_accent_validated() {
    // Absent: both optional.
    let m = load_module(Path::new("tests/fixtures/mini")).unwrap();
    assert_eq!(m.glyph, None);
    assert_eq!(m.accent, None);

    let manifest = |extra: &str| {
        let tmp = fixture_copy();
        let p = tmp.path().join("module.toml");
        let s = fs::read_to_string(&p).unwrap();
        fs::write(&p, format!("{s}{extra}")).unwrap();
        tmp
    };

    // Valid: 1–3 characters (counted as characters, not bytes) and #rrggbb.
    for (glyph, accent) in [("py", "#7DCFFF"), ("v", "#a8e6a1"), ("λ→x", "#000000")] {
        let tmp = manifest(&format!("glyph = \"{glyph}\"\naccent = \"{accent}\"\n"));
        let m = load_module(tmp.path()).unwrap();
        assert_eq!(m.glyph.as_deref(), Some(glyph));
        assert_eq!(m.accent.as_deref(), Some(accent));
    }

    // The fixture manifest has 5 lines, so an appended key lands on line 6.
    for (extra, field) in [
        ("glyph = \"\"\n", "glyph"),
        ("glyph = \"abcd\"\n", "glyph"),
        ("glyph = \"  \"\n", "glyph"),
        ("glyph = \"a\\u0007\"\n", "glyph"),
        ("glyph = \"\\t\"\n", "glyph"),
        ("accent = \"blue\"\n", "accent"),
        ("accent = \"#fff\"\n", "accent"),
        ("accent = \"#12345g\"\n", "accent"),
        ("accent = \"7DCFFF\"\n", "accent"),
    ] {
        let tmp = manifest(extra);
        let errs = load_module(tmp.path()).unwrap_err();
        assert!(
            errs.iter().any(|d| slashed(d).contains("module.toml:6:")
                && d.message.contains(&format!("`{field}`"))
                && (field != "glyph" || d.message.contains("1 to 3 visible characters"))),
            "{extra}: {errs:?}"
        );
    }
}

/// Writes `builds_on = <list>` into a fixture lesson's front matter, after its
/// first line, so the key sits on line 2 of lesson.md.
fn with_builds_on(lesson: &str, list: &str) -> tempfile::TempDir {
    let tmp = fixture_copy();
    let p = tmp.path().join(format!("01-basics/{lesson}/lesson.md"));
    let s =
        fs::read_to_string(&p)
            .unwrap()
            .replacen("+++\n", &format!("+++\nbuilds_on = {list}\n"), 1);
    fs::write(&p, s).unwrap();
    tmp
}

#[test]
fn builds_on_defaults_to_empty_and_names_earlier_lessons() {
    let m = load_module(Path::new("tests/fixtures/mini")).unwrap();
    assert!(m.lesson("02-file").unwrap().builds_on.is_empty());

    let tmp = with_builds_on("02-file", "[\"01-hello\"]");
    let m = load_module(tmp.path()).unwrap();
    assert_eq!(m.lesson("02-file").unwrap().builds_on, ["01-hello"]);
}

#[test]
fn builds_on_must_name_earlier_lessons() {
    for (lesson, list, want) in [
        ("01-hello", "[\"02-file\"]", "comes later"),
        ("02-file", "[\"99-nope\"]", "no lesson \"99-nope\""),
        ("02-file", "[\"02-file\"]", "can't build on itself"),
    ] {
        let tmp = with_builds_on(lesson, list);
        let errs = load_module(tmp.path()).unwrap_err();
        assert!(
            errs.iter()
                .any(|d| slashed(d).contains(&format!("{lesson}/lesson.md:2:"))
                    && d.message.contains(want)),
            "{lesson} {list}: {errs:?}"
        );
    }
}

/// Rewrites the fixture's file lesson, loads the module and returns its diagnostics as text.
fn load_with_file_lesson(edit: impl Fn(&str) -> String) -> Vec<String> {
    let tmp = fixture_copy();
    let p = tmp.path().join("01-basics/02-file/lesson.md");
    let s = edit(&fs::read_to_string(&p).unwrap());
    fs::write(&p, s).unwrap();
    load_module(tmp.path())
        .unwrap_err()
        .iter()
        .map(slashed)
        .collect()
}

#[test]
fn unknown_front_matter_key_is_an_error() {
    let errs = load_with_file_lesson(|s| s.replace("editable =", "edtiable ="));
    assert!(
        errs.iter()
            .any(|e| e
                .ends_with("02-file/lesson.md:3: unknown key `edtiable` in lesson front matter")),
        "{errs:?}"
    );
}

#[test]
fn top_level_key_after_run_table_is_explained() {
    let errs = load_with_file_lesson(|s| {
        s.replace("project = true\n", "").replace(
            "cmd = [\"cat\", \"notes.txt\"]\n",
            "cmd = [\"cat\", \"notes.txt\"]\nproject = true\n",
        )
    });
    let want = "02-file/lesson.md:12: unknown key `project` in [run] — keys after a [table] header belong to that table; move it above [check]/[run]";
    assert!(errs.iter().any(|e| e.ends_with(want)), "{errs:?}");
}

#[test]
fn unknown_check_key_is_an_error() {
    let errs = load_with_file_lesson(|s| {
        s.replace(
            "file = \"notes.txt\"\n",
            "file = \"notes.txt\"\nordred = true\n",
        )
    });
    assert!(
        errs.iter()
            .any(|e| e.ends_with("02-file/lesson.md:9: unknown key `ordred` in [check]")),
        "{errs:?}"
    );
}

#[test]
fn unknown_module_key_is_an_error() {
    let tmp = fixture_copy();
    let p = tmp.path().join("module.toml");
    let s = fs::read_to_string(&p)
        .unwrap()
        .replace("summary =", "sumary =");
    fs::write(&p, s).unwrap();
    let errs: Vec<String> = load_module(tmp.path())
        .unwrap_err()
        .iter()
        .map(slashed)
        .collect();
    assert!(
        errs.iter()
            .any(|e| e.ends_with("module.toml:5: unknown key `sumary` in module.toml")),
        "{errs:?}"
    );
}

#[test]
fn unknown_key_line_is_the_offending_one_not_an_earlier_valid_one() {
    let errs = load_with_file_lesson(|s| {
        let check =
            "[check]\ntype = \"file_equals\"\nfile = \"notes.txt\"\nexpected = \"done\\n\"\n";
        assert!(s.contains(check));
        s.replace(
            check,
            "[check]\ntype = \"criteria\"\n\n[[check.items]]\nname = \"one\"\n[check.items.check]\ntype = \"command\"\nrun = [\"true\"]\ntimeout_secs = 5\n\n[[check.items]]\nname = \"two\"\n[check.items.check]\ntype = \"file_equals\"\nfile = \"notes.txt\"\nexpected = \"done\\n\"\n\n[[check.items]]\nname = \"three\"\n[check.items.check]\ntype = \"file_contains\"\nfile = \"notes.txt\"\nneedles = [\"done\"]\ntimeout_secs = 5\n",
        )
    });
    // Line 1 is `+++`; the third item's `timeout_secs` is front-matter line 29.
    assert!(
        errs.iter().any(|e| e
            .ends_with("02-file/lesson.md:29: unknown key `timeout_secs` in [check.items.check]")),
        "{errs:?}"
    );
}

#[test]
fn assets_dir_is_not_a_chapter() {
    let tmp = fixture_copy();
    fs::create_dir_all(tmp.path().join("assets")).unwrap();
    fs::write(tmp.path().join("assets/dog.png"), b"\x89PNG\r\n\x1a\n").unwrap();
    let m = load_module(tmp.path()).unwrap();
    assert_eq!(m.chapters.len(), 1);
    assert_eq!(m.chapters[0].dir, "01-basics");
}

fn answers_lesson_diagnostics(edit: impl Fn(&str) -> String) -> Vec<String> {
    let tmp = tempfile::tempdir().unwrap();
    copy_dir(Path::new("tests/fixtures_answers/multi"), tmp.path());
    let p = tmp.path().join("01-bill/01-receipt/lesson.md");
    let s = edit(&fs::read_to_string(&p).unwrap());
    fs::write(&p, s).unwrap();
    match load_module(tmp.path()) {
        Ok(_) => vec![],
        Err(d) => d.iter().map(slashed).collect(),
    }
}

#[test]
fn answers_check_loads() {
    let m = load_module(Path::new("tests/fixtures_answers/multi")).unwrap();
    let l = m.lesson("receipt").unwrap();
    assert!(matches!(l.check, trainer::check::CheckSpec::Answers { .. }));
}

#[test]
fn unknown_answers_item_key_reports_its_line() {
    let errs =
        answers_lesson_diagnostics(|s| s.replace("label = \"Who paid\"", "labl = \"Who paid\""));
    assert!(
        errs.iter()
            .any(|e| e.ends_with("01-receipt/lesson.md:16: unknown key `labl` in [[check.items]]")),
        "{errs:?}"
    );
}

#[test]
fn answers_check_needs_an_answer_work_area() {
    let errs = answers_lesson_diagnostics(|s| {
        s.replace("work_area = \"answer\"", "work_area = \"editor\"")
    });
    assert!(
        errs.iter().any(|e| e
            .ends_with("01-receipt/lesson.md:6: an answers check needs work_area = \"answer\"")),
        "{errs:?}"
    );
}

/// Final review: naming a lesson that exists but failed to load says so,
/// rather than claiming there is no such lesson.
#[test]
fn builds_on_a_lesson_that_failed_to_load_says_so() {
    for (key_line, name) in [("", "01-hello"), ("key = \"hello-key\"\n", "hello-key")] {
        let tmp = with_builds_on("02-file", &format!("[\"{name}\"]"));
        let p = tmp.path().join("01-basics/01-hello/lesson.md");
        let s = fs::read_to_string(&p).unwrap().replacen(
            "+++\n",
            &format!("+++\n{key_line}bogus_field = 1\n"),
            1,
        );
        fs::write(&p, s).unwrap();
        let errs = load_module(tmp.path()).unwrap_err();
        let msgs: Vec<String> = errs.iter().map(slashed).collect();
        assert!(
            msgs.iter().any(|m| m.contains("02-file/lesson.md:2:")
                && m.contains(&format!("names \"{name}\", which failed to load"))),
            "{msgs:?}"
        );
        assert!(
            !msgs.iter().any(|m| m.contains("there is no lesson")),
            "{msgs:?}"
        );
    }
}

/// `tests/fixtures/mini` copied to `dest` with its version set to `version`.
fn mini_at(dest: &Path, version: &str) {
    copy_dir(Path::new("tests/fixtures/mini"), dest);
    let toml = dest.join("module.toml");
    let text = fs::read_to_string(&toml)
        .unwrap()
        .replace("version = \"0.1.0\"", &format!("version = \"{version}\""));
    fs::write(toml, text).unwrap();
}

#[test]
fn dev_folder_wins_over_download_with_diagnostic() {
    let dev = tempfile::tempdir().unwrap();
    mini_at(&dev.path().join("mini"), "0.1.0");
    let data = tempfile::tempdir().unwrap();
    mini_at(&data.path().join("modules/mini@0.2.0"), "0.2.0");

    let lib = trainer::module::load_library(dev.path(), Some(data.path()));
    assert_eq!(lib.modules.len(), 1, "{:?}", lib.errors);
    assert_eq!(lib.modules[0].root, dev.path().join("mini"));
    assert_eq!(lib.modules[0].version, "0.1.0");
    assert_eq!(lib.errors.len(), 1, "reported once: {:?}", lib.errors);
    assert!(
        lib.errors[0].message.contains("module `mini` is also in")
            && lib.errors[0].message.contains("wins over a download"),
        "{:?}",
        lib.errors
    );
    assert!(lib.notes.is_empty(), "{:?}", lib.notes);

    // Two clashing folders in the modules folder still load neither, and
    // a download doesn't step in for them.
    mini_at(&dev.path().join("mini-copy"), "0.1.0");
    let lib = trainer::module::load_library(dev.path(), Some(data.path()));
    assert!(lib.modules.is_empty(), "{:?}", lib.modules.len());
    assert!(lib
        .errors
        .iter()
        .any(|d| d.message.starts_with("duplicate module id `mini`")));

    // Without a data dir, only the modules folder loads (the server role).
    let (mods, _) = load_modules(dev.path());
    assert!(mods.is_empty());
}

#[test]
fn older_downloaded_version_kept_but_not_loaded() {
    let empty = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let downloads = data.path().join("modules");
    mini_at(&downloads.join("mini@0.1.0"), "0.1.0");
    mini_at(&downloads.join("mini@0.2.0"), "0.2.0");

    let lib = trainer::module::load_library(empty.path(), Some(data.path()));
    assert!(lib.errors.is_empty(), "{:?}", lib.errors);
    assert_eq!(lib.modules.len(), 1);
    assert_eq!(lib.modules[0].version, "0.2.0");
    assert!(
        downloads.join("mini@0.1.0/module.toml").is_file(),
        "kept on disk"
    );
    assert_eq!(lib.notes.len(), 1, "{:?}", lib.notes);
    assert_eq!(lib.notes[0].file, downloads.join("mini@0.1.0"));
    assert!(
        lib.notes[0].message.contains("mini 0.1.0"),
        "{:?}",
        lib.notes
    );

    // Numeric, not text: 0.10.0 is newer than 0.2.0. A version that
    // doesn't parse is reported and never loaded.
    mini_at(&downloads.join("mini@0.10.0"), "0.10.0");
    mini_at(&downloads.join("mini@9.0.0-beta"), "9.0.0-beta");
    let lib = trainer::module::load_library(empty.path(), Some(data.path()));
    assert_eq!(lib.modules.len(), 1);
    assert_eq!(lib.modules[0].version, "0.10.0");
    assert_eq!(lib.notes.len(), 2, "{:?}", lib.notes);
    assert_eq!(lib.errors.len(), 1, "{:?}", lib.errors);
    assert!(lib.errors[0].message.contains("isn't MAJOR.MINOR.PATCH"));

    // A broken newest version falls back to the next one down.
    fs::remove_file(downloads.join("mini@0.10.0/module.toml")).unwrap();
    let lib = trainer::module::load_library(empty.path(), Some(data.path()));
    assert_eq!(lib.modules.len(), 1);
    assert_eq!(lib.modules[0].version, "0.2.0");

    assert_eq!(trainer::module::parse_version("1.2.3"), Some((1, 2, 3)));
    for bad in [
        "1.2", "1.2.3.4", "v1.2.3", "1.-2.3", "1.2.x", "", "1..3", "+1.2.3",
    ] {
        assert_eq!(trainer::module::parse_version(bad), None, "{bad}");
    }
}

/// A version part with a leading zero is a second name for a version
/// (`2.0.01` is `2.0.1`), so it is refused at load and at install.
#[test]
fn leading_zero_versions_are_refused() {
    for bad in ["2.0.01", "02.0.0", "0.00.1"] {
        assert_eq!(trainer::module::parse_version(bad), None, "{bad}");
    }
    assert_eq!(trainer::module::parse_version("0.0.0"), Some((0, 0, 0)));
    assert_eq!(
        trainer::module::parse_version("10.20.30"),
        Some((10, 20, 30))
    );

    let empty = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    for v in ["2.0.01", "02.0.0"] {
        mini_at(&data.path().join(format!("modules/mini@{v}")), v);
    }
    let lib = trainer::module::load_library(empty.path(), Some(data.path()));
    assert!(lib.modules.is_empty());
    assert_eq!(lib.errors.len(), 2, "{:?}", lib.errors);

    let src = tempfile::tempdir().unwrap();
    mini_at(&src.path().join("mini"), "2.0.01");
    let b = trainer::sync::bundle::build(
        &trainer::module::load_module(&src.path().join("mini")).unwrap(),
    )
    .unwrap();
    let to = tempfile::tempdir().unwrap();
    let err = trainer::sync::bundle::install(to.path(), &b).unwrap_err();
    assert!(err[0].message.contains("MAJOR.MINOR.PATCH"), "{err:?}");
}

/// A staging folder left by an install that was cut short is removed once
/// it is over an hour old; a fresh one (an install in progress) and a
/// link are left alone.
#[cfg(unix)]
#[test]
fn stale_staging_folders_are_swept() {
    let set_mtime = |p: &Path, age: std::time::Duration| {
        fs::File::open(p)
            .unwrap()
            .set_modified(std::time::SystemTime::now() - age)
            .unwrap();
    };
    let empty = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let downloads = data.path().join("modules");
    let stale = downloads.join(".staging-old");
    let fresh = downloads.join(".staging-new");
    fs::create_dir_all(stale.join("01-a")).unwrap();
    fs::write(stale.join("01-a/x.md"), "x").unwrap();
    fs::create_dir_all(&fresh).unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("keep.txt"), "keep").unwrap();
    std::os::unix::fs::symlink(outside.path(), downloads.join(".staging-link")).unwrap();
    std::os::unix::fs::symlink(outside.path(), stale.join("link")).unwrap();
    set_mtime(&stale, std::time::Duration::from_secs(2 * 60 * 60));

    let lib = trainer::module::load_library(empty.path(), Some(data.path()));
    assert!(lib.errors.is_empty(), "{:?}", lib.errors);
    assert!(!stale.exists(), "the stale staging folder is swept");
    assert!(fresh.exists(), "an install in progress is left alone");
    assert!(fs::symlink_metadata(downloads.join(".staging-link")).is_ok());
    assert!(
        outside.path().join("keep.txt").exists(),
        "links never followed"
    );
}
