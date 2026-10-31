//! `trainer check <module> <key> --work <dir>`: one lesson's check, run on a
//! folder exactly as the app runs it, printed as one JSON object.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

fn trainer(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_trainer"))
        .args(args)
        .output()
        .unwrap()
}

fn check(module: &Path, key: &str, work: &Path, extra: &[&str]) -> Output {
    let mut args = vec![
        "check".to_string(),
        module.to_string_lossy().into_owned(),
        key.to_string(),
        "--work".to_string(),
        work.to_string_lossy().into_owned(),
    ];
    args.extend(extra.iter().map(|s| s.to_string()));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    trainer(&args)
}

/// The single JSON object `check` prints on stdout.
fn outcome(out: &Output) -> Value {
    let text = String::from_utf8_lossy(&out.stdout);
    serde_json::from_str(text.trim()).unwrap_or_else(|e| panic!("{e}: {text:?}"))
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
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

const MINI: &str = "tests/fixtures/mini";

#[test]
fn a_passing_check_prints_its_outcome_and_exits_0() {
    let work = tempfile::tempdir().unwrap();
    fs::write(work.path().join("notes.txt"), "done\n").unwrap();
    let out = check(Path::new(MINI), "02-file", work.path(), &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let o = outcome(&out);
    assert_eq!(o["passed"], true, "{o}");
    assert_eq!(o["failures"], serde_json::json!([]), "{o}");
    assert!(o.get("criteria").is_some(), "{o}");
}

#[test]
fn a_failing_check_exits_1_with_the_failure_in_the_json() {
    let work = tempfile::tempdir().unwrap();
    fs::write(work.path().join("notes.txt"), "todo\n").unwrap();
    let out = check(Path::new(MINI), "02-file", work.path(), &[]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let o = outcome(&out);
    assert_eq!(o["passed"], false, "{o}");
    let first = o["failures"][0].as_str().unwrap_or_default();
    assert!(first.contains("notes.txt"), "{o}");
}

#[test]
fn an_unknown_key_exits_2() {
    let work = tempfile::tempdir().unwrap();
    let out = check(Path::new(MINI), "no-such-lesson", work.path(), &[]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("no-such-lesson"), "{}", stderr(&out));
    assert!(stdout(&out).is_empty(), "{}", stdout(&out));
}

#[test]
fn a_missing_work_folder_exits_2_and_is_not_created() {
    let base = tempfile::tempdir().unwrap();
    let work = base.path().join("nowhere");
    let out = check(Path::new(MINI), "02-file", &work, &[]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("nowhere"), "{}", stderr(&out));
    assert!(!work.exists());
}

#[test]
fn a_module_that_does_not_load_prints_its_problems_and_exits_2() {
    let t = tempfile::tempdir().unwrap();
    copy_dir(Path::new(MINI), t.path());
    fs::write(
        t.path().join("module.toml"),
        "id = \"mini\"\nglyf = \"x\"\n",
    )
    .unwrap();
    let work = tempfile::tempdir().unwrap();
    let out = check(t.path(), "02-file", work.path(), &[]);
    assert_eq!(out.status.code(), Some(2));
    // Printed like `validate` prints them: file:line: reason.
    assert!(stdout(&out).contains("module.toml:"), "{}", stdout(&out));
}

#[test]
fn usage_errors_exit_2() {
    assert_eq!(trainer(&["check"]).status.code(), Some(2));
    assert_eq!(trainer(&["check", MINI, "02-file"]).status.code(), Some(2));
}

#[test]
fn an_answer_lesson_takes_the_answer_from_the_command_line() {
    let work = tempfile::tempdir().unwrap();
    let right = check(
        Path::new(MINI),
        "01-hello",
        work.path(),
        &["--answer", "hello"],
    );
    assert_eq!(right.status.code(), Some(0), "{}", stderr(&right));
    assert_eq!(outcome(&right)["passed"], true);

    let wrong = check(
        Path::new(MINI),
        "01-hello",
        work.path(),
        &["--answer", "bye"],
    );
    assert_eq!(wrong.status.code(), Some(1));
    let o = outcome(&wrong);
    assert!(o["failures"][0].as_str().unwrap().contains("bye"), "{o}");
    // Nothing was written into the folder.
    assert_eq!(fs::read_dir(work.path()).unwrap().count(), 0);
}

#[test]
fn an_answer_lesson_without_an_answer_reads_the_working_copy() {
    let work = tempfile::tempdir().unwrap();
    fs::write(work.path().join("answer.txt"), "hello\n").unwrap();
    let out = check(Path::new(MINI), "01-hello", work.path(), &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
}

/// A module with one lesson-mode Neovim lesson whose check is the given
/// shell script (it never starts Neovim).
fn sandbox_module(script: &str) -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    let root = t.path();
    fs::write(
        root.join("module.toml"),
        "id = \"sbx\"\nversion = \"0.1.0\"\ntitle = \"Sandbox\"\nkind = \"tech\"\n",
    )
    .unwrap();
    let lesson = root.join("01-ch/01-cfg");
    fs::create_dir_all(lesson.join("config/nvim")).unwrap();
    fs::write(root.join("01-ch/_chapter.md"), "# Chapter\n").unwrap();
    fs::write(lesson.join("config/nvim/init.lua"), "-- start\n").unwrap();
    fs::write(lesson.join("check.sh"), script).unwrap();
    fs::write(
        lesson.join("lesson.md"),
        "+++\nkey = \"cfg\"\nwork_area = \"neovim\"\nnvim_config = \"lesson\"\n\
         editable = [\"config/nvim/init.lua\"]\nproject = true\n\n[check]\ntype = \"command\"\n\
         run = [\"sh\", \"-c\", \"exec sh \\\"$LESSON_DIR/check.sh\\\"\"]\n+++\n\
         # Config\n\n## Concept\n\nc\n\n## Example\n\ne\n\n## Try it\n\nt\n\n## Check\n\nk\n",
    )
    .unwrap();
    t
}

/// The same `MODULE_DIR`, `LESSON_DIR`, `WORK_DIR` and Neovim sandbox as
/// the app's checks, all absolute, from a relative `--work`.
#[cfg(feature = "local")]
#[test]
fn a_lesson_mode_check_gets_the_sandbox_and_the_three_folders() {
    // Paths are compared in POSIX form: on Windows (Git Bash) the app hands on C:\... paths
    // and pwd prints /c/..., so cygpath -u turns each into the form pwd uses. On Windows
    // XDG_DATA_DIRS is the working copy's data folder (trainer::nvim::lesson_env says why).
    let script = r#"
fail() { printf '{"fail": "%s"}\n' "$1"; }
u() { if command -v cygpath >/dev/null 2>&1; then cygpath -u "$1"; else printf '%s' "$1"; fi; }
W=$(u "$WORK_DIR")
[ "$W" = "$(pwd)" ] || fail "WORK_DIR is not the working directory"
case "$(u "$MODULE_DIR")" in /*) ;; *) fail "MODULE_DIR is not absolute" ;; esac
[ "$(u "$LESSON_DIR")" = "$(u "$MODULE_DIR")/01-ch/01-cfg" ] || fail "LESSON_DIR is not the lesson folder"
[ "$(u "$XDG_CONFIG_HOME")" = "$W/config" ] || fail "XDG_CONFIG_HOME"
[ "$(u "$XDG_DATA_HOME")" = "$W/data" ] || fail "XDG_DATA_HOME"
[ "$(u "$XDG_STATE_HOME")" = "$W/state" ] || fail "XDG_STATE_HOME"
[ "$(u "$XDG_CACHE_HOME")" = "$W/cache" ] || fail "XDG_CACHE_HOME"
[ "$(u "$XDG_CONFIG_DIRS")" = "$W/.xdg-none" ] || fail "XDG_CONFIG_DIRS"
[ "$(u "$XDG_DATA_DIRS")" = "$W/@DATA_DIRS@" ] || fail "XDG_DATA_DIRS"
[ "$(env | grep -c '^XDG_')" = 6 ] || fail "not exactly six XDG variables"
[ -f config/nvim/init.lua ] || fail "the working copy is not the one given"
echo '{"done": true}'
"#
    .replace(
        "@DATA_DIRS@",
        if cfg!(windows) { "data" } else { ".xdg-none" },
    );
    let m = sandbox_module(&script);
    let base = tempfile::tempdir().unwrap();
    fs::create_dir_all(base.path().join("w/config/nvim")).unwrap();
    fs::write(base.path().join("w/config/nvim/init.lua"), "-- mine\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_trainer"))
        .current_dir(base.path())
        .env("XDG_CONFIG_HOME", "/should/not/leak")
        .arg("check")
        .arg(m.path())
        .args(["cfg", "--work", "w"])
        .output()
        .unwrap();
    let o = outcome(&out);
    assert_eq!(out.status.code(), Some(0), "{o} {}", stderr(&out));
    assert_eq!(o["passed"], true, "{o}");
}

/// The build without `local` runs no code: a code-running check is refused
/// with the app's reason, and exits 2.
#[cfg(not(feature = "local"))]
#[test]
fn the_server_build_refuses_code_running_checks() {
    let m = sandbox_module("echo '{\"done\": true}'\n");
    let work = tempfile::tempdir().unwrap();
    let out = check(m.path(), "cfg", work.path(), &[]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).contains(trainer::process::LOCAL_ONLY),
        "{}",
        stderr(&out)
    );
    assert!(stdout(&out).is_empty(), "{}", stdout(&out));
    // Answer checks run no code, so they still work.
    let answer = check(
        Path::new(MINI),
        "01-hello",
        work.path(),
        &["--answer", "hello"],
    );
    assert_eq!(answer.status.code(), Some(0));
}

/// A module downloaded into a data folder (`<data>/modules/<id>@<version>`)
/// is code from elsewhere. The app asks before running it; `trainer check`
/// can't ask and never opens a progress store, so it refuses to run its
/// code. Checks that run nothing still work, as in the app. (The build
/// without `local` refuses every code-running check first, as above.)
#[cfg(feature = "local")]
#[test]
fn a_downloaded_module_is_refused_when_its_check_runs_code() {
    let data = tempfile::tempdir().unwrap();
    let src = sandbox_module("exit 0\n");
    let dl = data.path().join("modules/sbx@0.1.0");
    copy_dir(src.path(), &dl);
    let work = tempfile::tempdir().unwrap();
    let out = check(&dl, "cfg", work.path(), &[]);
    assert_eq!(out.status.code(), Some(2), "{}", stdout(&out));
    assert!(stderr(&out).contains("downloaded"), "{}", stderr(&out));
    assert!(stdout(&out).is_empty(), "{}", stdout(&out));
    assert!(!data.path().join("progress.db").exists());

    let mini = data.path().join("modules/mini@0.1.0");
    copy_dir(Path::new(MINI), &mini);
    let answer = check(&mini, "01-hello", work.path(), &["--answer", "hello"]);
    assert_eq!(answer.status.code(), Some(0), "{}", stderr(&answer));
}

/// The fixture's real Neovim checks: the starter fails, the solution passes,
/// and neither run writes a file into the working copy (F17). Neovim's own
/// `rplugin.vim` does create the empty folder `data/nvim/` at start, as the
/// pane does, so only files are compared.
#[cfg(feature = "local")]
#[test]
fn the_nvim_fixture_checks_run_and_leave_the_working_copy_alone() {
    let m = Path::new("tests/fixtures_nvim/nvimcfg");
    let lesson = m.join("01-config/01-opts");
    let work = tempfile::tempdir().unwrap();
    let init = work.path().join("config/nvim/init.lua");
    fs::create_dir_all(init.parent().unwrap()).unwrap();
    let files = |dir: &Path| {
        let mut v: Vec<_> = walk(dir);
        v.sort();
        v
    };

    fs::copy(lesson.join("config/nvim/init.lua"), &init).unwrap();
    let before = files(work.path());
    let starter = check(m, "opts", work.path(), &[]);
    assert_eq!(starter.status.code(), Some(1), "{}", stderr(&starter));
    assert_eq!(files(work.path()), before);

    fs::copy(
        m.join("solutions/01-config/01-opts/config/nvim/init.lua"),
        &init,
    )
    .unwrap();
    let solved = check(m, "opts", work.path(), &[]);
    assert_eq!(solved.status.code(), Some(0), "{}", stdout(&solved));
    assert_eq!(files(work.path()), before);
}

#[cfg(feature = "local")]
/// Every file under `dir`.
fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            out.extend(walk(&p));
        } else {
            out.push(p);
        }
    }
    out
}

/// A working copy for a fixture lesson: its `editable` files, then `init`
/// as `config/nvim/init.lua`.
#[cfg(feature = "local")]
fn nvim_work(lesson: &str, init: &str) -> tempfile::TempDir {
    let m = trainer::module::load_module(Path::new(NVIMCFG)).unwrap();
    let l = m.lesson(lesson).unwrap();
    let work = tempfile::tempdir().unwrap();
    for f in &l.editable {
        let dest = work.path().join(f);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::copy(l.dir.join(f), dest).unwrap();
    }
    fs::write(work.path().join("config/nvim/init.lua"), init).unwrap();
    work
}

#[cfg(feature = "local")]
const NVIMCFG: &str = "tests/fixtures_nvim/nvimcfg";

#[cfg(feature = "local")]
const GOOD_OPTS: &str = "vim.o.number = true\nvim.o.tabstop = 4\n";

#[cfg(feature = "local")]
const GOOD_PROJ: &str = "vim.o.number = true\nvim.g.mapleader = \" \"\n\
    require(\"greet\").setup({ name = \"Sam\" })\n\
    vim.keymap.set(\"n\", \"<leader>g\", require(\"greet\").hello)\n";

/// Every way a config can end Neovim early, which exits 0 before or during
/// the check, fails as "didn't finish" (or the guard's clearer line), on top
/// of a config that is otherwise right.
#[cfg(feature = "local")]
#[test]
fn a_config_that_ends_neovim_early_never_passes() {
    let m = Path::new(NVIMCFG);
    let good = nvim_work("opts", GOOD_OPTS);
    assert_eq!(check(m, "opts", good.path(), &[]).status.code(), Some(0));
    let didnt_finish = "the check didn't finish — does your init.lua quit or exit?";
    for quit in [
        "vim.cmd(\"qall!\")",
        "os.exit(0)",
        "vim.cmd(\"cquit 0\")",
        "vim.api.nvim_create_autocmd(\"BufEnter\", { command = \"qall!\" })",
    ] {
        let work = nvim_work("opts", &format!("{GOOD_OPTS}{quit}\n"));
        let out = check(m, "opts", work.path(), &[]);
        assert_eq!(out.status.code(), Some(1), "{quit}: {}", stdout(&out));
        let o = outcome(&out);
        assert_eq!(
            o["failures"],
            serde_json::json!([didnt_finish]),
            "{quit}: {o}"
        );
    }

    // During press(): os.exit skips every autocommand, so only the missing
    // done line can catch it; :q! is caught earlier by the guard.
    let good = nvim_work("proj", GOOD_PROJ);
    assert_eq!(check(m, "proj", good.path(), &[]).status.code(), Some(0));
    for (rhs, want) in [
        ("function() os.exit(0) end", didnt_finish),
        (
            "\"<cmd>q!<cr>\"",
            "Neovim quit before the check finished: something in your config quits Neovim",
        ),
    ] {
        let init = GOOD_PROJ.replace("require(\"greet\").hello)", &format!("{rhs})"));
        let work = nvim_work("proj", &init);
        let out = check(m, "proj", work.path(), &[]);
        assert_eq!(out.status.code(), Some(1), "{rhs}: {}", stdout(&out));
        let o = outcome(&out);
        let greet = &o["criteria"][1];
        assert_eq!(greet["failures"], serde_json::json!([want]), "{rhs}: {o}");
        assert_eq!(o["criteria"][0]["passed"], true, "{rhs}: {o}");
    }
}

/// `silent!` still sets `v:errmsg`, but the config carried on: a message
/// with no `init.lua:N` is not a start-up error.
#[cfg(feature = "local")]
#[test]
fn a_silenced_error_is_not_a_start_up_error() {
    let work = nvim_work(
        "opts",
        &format!("vim.cmd(\"silent! colorscheme nosuch\")\n{GOOD_OPTS}"),
    );
    let out = check(Path::new(NVIMCFG), "opts", work.path(), &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
}

/// The fixture words a start-up error as AUTHORING §8.2's rule asks:
/// "Neovim stopped reading <file> at line N: <message>" (F12).
#[cfg(feature = "local")]
#[test]
fn a_start_up_error_names_the_file_and_line() {
    let work = nvim_work("opts", "vim.o.number = true\nvim.o.tabstop = \"four\"\n");
    let out = check(Path::new(NVIMCFG), "opts", work.path(), &[]);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    let o = outcome(&out);
    let failures = o["failures"].as_array().unwrap();
    assert_eq!(failures.len(), 1, "{o}");
    let msg = failures[0].as_str().unwrap();
    assert!(
        msg.starts_with("Neovim stopped reading init.lua at line 2: "),
        "{msg}"
    );
}
