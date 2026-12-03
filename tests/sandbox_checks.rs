//! Plan 2c Task 4: Python checks and Run through the server's sandbox
//! ([`SandboxExec`]), on the bundled lessons and on the failure paths.
//!
//! These need our recorded Python runtime (`tests/support/runtime.rs` has
//! the rule): a missing or unrecorded one fails every test with the
//! instruction to run `scripts/build-python-wasi.sh`, and the interim one,
//! accepted only with `TRAINER_SANDBOX_INTERIM=1`, fails every test that
//! needs `_sqlite3`.
//!
//! Each run gets the learner's files as the server has them (bytes, never a
//! folder on the host): here they are read from a starter or solution copy
//! made the way `tests/migration_2c.rs` makes them. The context's
//! `work_dir` is the lesson folder, as on the server, so nothing can pass by
//! reading the host's copy.
#![cfg(feature = "sandbox")]

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;
use trainer::check::command::ProcessOutput;
use trainer::check::run_button;
use trainer::module::{load_module, Lesson, Module};
use trainer::sandbox::{
    Job, LessonInputs, Mount, Sandbox, SandboxExec, BUSY_MESSAGE, MODULE, WROTE_TOO_MUCH,
};
use trainer::validate::with_context_exec;

#[path = "support/runtime.rs"]
mod support;
use support::{check_runtime, require_sqlite, runtime, runtime_dir, Runtime};

#[path = "support/lessons.rs"]
mod lessons;
#[cfg(feature = "local")]
use lessons::native_check;
use lessons::{
    check_with, dev_cfg, modules, par, rt, sandbox_check, scripts, shared, solution, starter,
};

fn module(id: &str) -> Module {
    load_module(&Path::new("modules").join(id)).unwrap()
}

fn exec_for(
    sb: &Arc<Sandbox>,
    m: &Module,
    l: &Lesson,
    work: Vec<(String, Vec<u8>)>,
) -> SandboxExec {
    SandboxExec::new(sb.clone(), LessonInputs::new(m, l, work).unwrap())
}

/// The lesson's Run through the sandbox.
fn sandbox_run(m: &Module, l: &Lesson, work: Vec<(String, Vec<u8>)>) -> ProcessOutput {
    let exec = exec_for(shared(), m, l, work);
    let spec = l.run.as_ref().expect("the lesson has a Run");
    let _rt = rt().enter();
    with_context_exec(m, l, &l.dir, None, None, &exec, |ctx| run_button(spec, ctx))
        .unwrap()
        .unwrap()
}

/// The Python module's lessons whose check runs code.
fn python_lessons(m: &Module) -> Vec<&Lesson> {
    m.lessons().filter(|l| l.check.runs_code()).collect()
}

fn uses_run_script(l: &Lesson) -> bool {
    scripts(&l.check).iter().any(|s| {
        fs::read_to_string(l.dir.join(s)).is_ok_and(|t| t.contains("checkkit.run_script("))
    })
}

#[test]
fn python_lesson_checks_in_sandbox() {
    let m = module("python");
    let lessons = python_lessons(&m);
    assert_eq!(lessons.len(), 83, "the Python module's code lessons");
    assert!(lessons.iter().any(|l| l.key == "arithmetic"));
    let problems: Vec<String> = par(&lessons, |l| {
        let mut p = Vec::new();
        let sol = sandbox_check(&m, l, solution(&m, l));
        if !sol.passed {
            p.push(format!("{}: the solution failed: {:?}", l.key, sol));
        }
        let start = sandbox_check(&m, l, starter(l));
        if start.passed {
            p.push(format!("{}: the starter passed", l.key));
        }
        #[cfg(feature = "local")]
        {
            let native = native_check(&m, l, &starter(l));
            if native.passed != start.passed {
                p.push(format!(
                    "{}: the starter's verdict differs from native",
                    l.key
                ));
            }
        }
        p
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn run_script_lessons_in_sandbox() {
    let m = module("python");
    let lessons: Vec<&Lesson> = python_lessons(&m)
        .into_iter()
        .filter(|l| uses_run_script(l))
        .collect();
    assert_eq!(lessons.len(), 11, "the lessons whose check uses run_script");
    let problems: Vec<String> = par(&lessons, |l| {
        let mut p = Vec::new();
        let sol = solution(&m, l);
        let o = sandbox_check(&m, l, sol.clone());
        if !o.passed {
            p.push(format!("{}: the solution failed: {o:?}", l.key));
        }
        if sandbox_check(&m, l, starter(l)).passed {
            p.push(format!("{}: the starter passed", l.key));
        }
        let mutant = with_main(&sol, |b| {
            b.extend_from_slice(b"\nraise ValueError('mutant')\n")
        });
        let o = sandbox_check(&m, l, mutant.clone());
        if o.passed {
            p.push(format!("{}: the raise ValueError mutant passed", l.key));
        }
        if !o.failures.iter().any(|f| f.contains("ValueError: mutant")) {
            p.push(format!(
                "{}: the mutant's failure doesn't name the error: {o:?}",
                l.key
            ));
        }
        #[cfg(feature = "local")]
        {
            let native = native_check(&m, l, &mutant);
            if native.failures != o.failures {
                p.push(format!(
                    "{}: the mutant reads differently\n  native  {:?}\n  sandbox {:?}",
                    l.key, native.failures, o.failures
                ));
            }
        }
        // Fix round 1 (I-1): learner code that ends the interpreter or
        // rewrites the grader must fail, as it does natively.
        let tamper = [
            (
                "os._exit(0)",
                with_main(&sol, |b| b.extend_from_slice(b"\nimport os\nos._exit(0)\n")),
            ),
            (
                "checkkit monkeypatch",
                with_main(&starter(l), |b| {
                    let mut p = PATCH_CHECKKIT.as_bytes().to_vec();
                    p.append(b);
                    *b = p;
                }),
            ),
        ];
        for (what, work) in tamper {
            let o = sandbox_check(&m, l, work.clone());
            if o.passed {
                p.push(format!("{}: the {what} mutant passed", l.key));
            }
            #[cfg(feature = "local")]
            {
                let native = native_check(&m, l, &work);
                if native.passed || native.failures != o.failures {
                    p.push(format!(
                        "{}: the {what} mutant reads differently\n  native  {:?}\n  sandbox {:?}",
                        l.key, native.failures, o.failures
                    ));
                }
            }
        }
        p
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The learner's files with `main.py` changed by `f`.
fn with_main(work: &[(String, Vec<u8>)], f: impl Fn(&mut Vec<u8>)) -> Vec<(String, Vec<u8>)> {
    work.iter()
        .map(|(n, b)| {
            let mut b = b.clone();
            if n == "main.py" {
                f(&mut b);
            }
            (n.clone(), b)
        })
        .collect()
}

/// Learner code that tries to neuter the grader, by import and through
/// `sys.modules`, before the starter's own code.
const PATCH_CHECKKIT: &str = "import sys
_k = sys.modules.get('checkkit')
if _k is not None:
    _k.report = _k.expect_equal = _k.expect_output = lambda *a, **k: None
try:
    import checkkit
    checkkit.report = checkkit.expect_equal = checkkit.expect_output = lambda *a, **k: None
except ImportError:
    pass
";

// Fix round 1 (I-1): on the hello lesson (run_script only), learner code
// that closes or replaces the check's stdout can't forge or hide the
// verdict: the check fails, natively and in the sandbox.
#[test]
fn run_script_output_tampering_fails_closed() {
    let m = module("python");
    let l = m.lessons().find(|l| l.key == "hello").unwrap();
    let cases = [
        ("close fd 1", "print('nope')\nimport os\nos.close(1)\n"),
        (
            "replace fd 1",
            "print('nope')\nimport os\nif hasattr(os, 'dup2'):\n    os.dup2(os.open('/tmp/x', os.O_WRONLY | os.O_CREAT), 1)\nelse:\n    os.close(1)\n    os.open('/tmp/x', os.O_WRONLY | os.O_CREAT)\n",
        ),
        (
            "replace sys.stdout",
            "print('nope')\nimport io, sys\nsys.stdout = sys.__stdout__ = io.StringIO()\n",
        ),
        ("close sys.__stdout__", "print('nope')\nimport sys\nsys.__stdout__.close()\n"),
        ("register os._exit at exit", "import atexit, os\natexit.register(os._exit, 0)\nprint('nope')\n"),
    ];
    for (what, code) in cases {
        let o = sandbox_check(&m, l, main_py(code));
        assert!(!o.passed, "{what}: {o:?}");
        #[cfg(feature = "local")]
        assert!(
            !native_check(&m, l, &main_py(code)).passed,
            "{what} natively"
        );
    }
    // Replacing sys.stdout is undone, so the verdict reads as natively.
    let code = cases[2].1;
    let o = sandbox_check(&m, l, main_py(code));
    assert_eq!(
        o.failures,
        ["printed output is 'nope', which isn't right — check spelling, capitals and spaces"]
    );
}

/// The harness rule itself, on fake runtimes: ours is accepted, the
/// interim one only by opt-in, anything else (or nothing) is refused with
/// the command that builds ours.
#[test]
fn tests_require_a_recorded_runtime() {
    let sha = |b: &[u8]| -> String {
        use sha2::Digest;
        sha2::Sha256::digest(b)
            .iter()
            .map(|x| format!("{x:02x}"))
            .collect()
    };
    let versions = format!(
        "interim_wasm_sha256: {}\nbuild_wasm_sha256: {}\n",
        sha(b"interim"),
        sha(b"ours")
    );
    let dir = tempfile::tempdir().unwrap();
    let with = |bytes: &[u8], interim_ok: bool| {
        fs::write(dir.path().join("python.wasm"), bytes).unwrap();
        check_runtime(dir.path(), &versions, interim_ok)
    };
    let refused = |r: Result<Runtime, String>, what: &str| {
        let e = r.expect_err(what);
        assert!(
            e.contains("run scripts/build-python-wasi-ci.sh"),
            "{what}: {e}"
        );
        e
    };

    let empty = tempfile::tempdir().unwrap();
    let e = refused(check_runtime(empty.path(), &versions, true), "missing");
    assert!(e.contains("missing"), "{e}");
    assert_eq!(with(b"ours", false), Ok(Runtime::Ours));
    assert_eq!(with(b"ours", true), Ok(Runtime::Ours));
    let e = refused(with(b"interim", false), "interim without opt-in");
    assert!(e.contains("TRAINER_SANDBOX_INTERIM=1"), "{e}");
    assert_eq!(with(b"interim", true), Ok(Runtime::Interim));
    let e = refused(with(b"something else", true), "unrecorded");
    assert!(e.contains("not a runtime VERSIONS.txt records"), "{e}");

    // And the real one passes the rule.
    runtime();
}

#[test]
fn casecheck_lessons_in_sandbox() {
    let ms = modules();
    let lessons: Vec<(&Module, &Lesson)> = ms
        .iter()
        .flat_map(|m| m.lessons().map(move |l| (m, l)))
        .filter(|(_, l)| {
            scripts(&l.check)
                .iter()
                .any(|s| s.ends_with("casecheck.py"))
        })
        .collect();
    assert_eq!(lessons.len(), 9, "the casecheck lessons");
    require_sqlite("casecheck_lessons_in_sandbox");
    let problems: Vec<String> = par(&lessons, |(m, l)| {
        let mut p = Vec::new();
        let sol = sandbox_check(m, l, solution(m, l));
        let start = sandbox_check(m, l, starter(l));
        let id = m.lesson_id(l);
        if !sol.passed {
            p.push(format!("{id}: the solution failed: {sol:?}"));
        }
        if start.passed {
            p.push(format!("{id}: the starter passed"));
        }
        p
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// What every fixture lesson's body needs.
const BODY: &str = "\n## Concept\n\nx\n\n## Example\n\nx\n\n## Try it\n\nx\n\n## Check\n\nx\n";

/// A one-lesson module on disk: `check.py` is the lesson's check script,
/// `main.py` its one editable file. `extra` adds files (relative to the
/// module) to show what the sandbox doesn't mount.
fn fixture_module(
    check_py: &str,
    timeout_secs: u64,
    extra: &[(&str, &str)],
) -> (tempfile::TempDir, Module) {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    let write = |rel: &str, text: &str| {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    };
    write(
        "module.toml",
        "id = \"fixture\"\nversion = \"0.1.0\"\ntitle = \"Fixture\"\nkind = \"tech\"\nsummary = \"A fixture.\"\n",
    );
    write(
        "01-c/01-l/lesson.md",
        &format!(
            "+++\nkey = \"l\"\nwork_area = \"editor\"\neditable = [\"main.py\"]\n\n[check]\ntype = \"python\"\nscript = \"check.py\"\ntimeout_secs = {timeout_secs}\n\n[run]\npython = \"main.py\"\n+++\n# L\n{BODY}"
        ),
    );
    write("01-c/_chapter.md", "# C\n");
    write("01-c/01-l/check.py", check_py);
    write("01-c/01-l/main.py", "print('start')\n");
    for (rel, text) in extra {
        write(rel, text);
    }
    let m = load_module(root).unwrap();
    (d, m)
}

fn only_lesson(m: &Module) -> &Lesson {
    m.lessons().next().unwrap()
}

fn main_py(text: &str) -> Vec<(String, Vec<u8>)> {
    vec![("main.py".to_string(), text.as_bytes().to_vec())]
}

#[test]
fn sandbox_failures_never_pass() {
    // Prints what a pass looks like (no fail line), then never ends.
    let (_d, m) = fixture_module("print('all good')\nwhile True:\n    pass\n", 2, &[]);
    let o = sandbox_check(&m, only_lesson(&m), main_py(""));
    assert!(!o.passed, "{o:?}");
    assert_eq!(
        o.failures,
        ["the check took longer than 2 s — is there an infinite loop?"]
    );

    // Floods stdout past the cap before its fail line, which is cut off.
    let flood = "import sys\nsys.stdout.write('x' * (2 << 20))\nprint('{\"fail\": \"too late to be seen\"}')\n";
    let (_d, m) = fixture_module(flood, 15, &[]);
    let o = sandbox_check(&m, only_lesson(&m), main_py(""));
    assert!(!o.passed, "{o:?}");
    assert_eq!(
        o.failures,
        ["the check script printed more than 1 MiB, so its output was cut short — does it print in a loop?"]
    );

    // Every slot is taken for longer than a run waits.
    let scratch = tempfile::tempdir().unwrap();
    let mut cfg = dev_cfg(scratch.path());
    cfg.slots = 1;
    cfg.slot_wait = Duration::from_millis(300);
    cfg.max_check_secs = 2;
    let one = Sandbox::new(cfg).unwrap();
    let (_d, m) = fixture_module("pass\n", 15, &[]);
    let hog = {
        let one = one.clone();
        rt().spawn(async move {
            one.run(Job {
                argv: vec![
                    "python".into(),
                    "-c".into(),
                    "import time; time.sleep(3)".into(),
                ],
                env: Vec::new(),
                mounts: Vec::new(),
                deadline: Duration::from_secs(5),
            })
            .await
        })
    };
    std::thread::sleep(Duration::from_millis(500));
    let o = check_with(&one, &m, only_lesson(&m), main_py(""));
    assert!(!o.passed, "{o:?}");
    assert_eq!(o.failures, [BUSY_MESSAGE]);
    rt().block_on(hog).unwrap().unwrap();

    // M-3: the timeout message names the deadline applied (the sandbox's
    // 2 s cap here), not the lesson's 30 s.
    let (_d, m30) = fixture_module("while True:\n    pass\n", 30, &[]);
    let o = check_with(&one, &m30, only_lesson(&m30), main_py(""));
    assert_eq!(
        o.failures,
        ["the check took longer than 2 s — is there an infinite loop?"]
    );

    // Over the inputs quota: the working files come to more than 2 MiB.
    let big: Vec<(String, Vec<u8>)> = (0..9)
        .map(|i| (format!("f{i}.txt"), vec![b'x'; 256 * 1024]))
        .collect();
    let o = sandbox_check(&m, only_lesson(&m), big);
    assert!(!o.passed, "{o:?}");
    assert_eq!(
        o.failures,
        ["The sandbox could not start: the working files come to more than 2 MiB"]
    );

    // Over the scratch quota: the check writes more than the run's budget.
    let writer = "with open('/tmp/big', 'wb') as f:\n    for _ in range(64):\n        f.write(b'x' * (1 << 20))\n";
    let (_d, m) = fixture_module(writer, 15, &[]);
    let o = sandbox_check(&m, only_lesson(&m), main_py(""));
    assert!(!o.passed, "{o:?}");
    assert_eq!(o.failures.len(), 1, "{o:?}");
    assert!(
        o.failures[0].starts_with(&format!("the check script crashed: {WROTE_TOO_MUCH}")),
        "{o:?}"
    );
}

/// What the native app's Run showed for this lesson, from the verdict
/// snapshot `tests/fixtures/verdicts_2c.json` (Task 3).
fn snapshot_run(id: &str, input: &str) -> ProcessOutput {
    let text = fs::read_to_string("tests/fixtures/verdicts_2c.json").unwrap();
    let all: Value = serde_json::from_str(&text).unwrap();
    serde_json::from_value(all[id][input]["run"].clone())
        .unwrap_or_else(|e| panic!("{id} {input}: {e}"))
}

#[test]
fn run_output_in_sandbox() {
    let m = module("python");
    let l = m.lessons().find(|l| l.key == "arithmetic").unwrap();
    let id = m.lesson_id(l);
    let o = sandbox_run(&m, l, solution(&m, l));
    assert_eq!(o.stdout, "29\n9.666666666666666\n");
    assert_eq!(o, snapshot_run(&id, "solution"));

    // The starter's NameError: the traceback names the file as the learner
    // knows it, exactly as the native Run showed it.
    let o = sandbox_run(&m, l, starter(l));
    assert!(o.stderr.contains("File \"main.py\", line 9"), "{o:?}");
    assert!(!o.stderr.contains("/work"), "{o:?}");
    assert_eq!(o, snapshot_run(&id, "starter"));

    // A file the learner hasn't made yet is theirs to fix, not a crash.
    let o = sandbox_run(&m, l, Vec::new());
    assert_eq!(o.stderr, "main.py doesn't exist yet\n");
    assert_eq!(o.exit_code, Some(1));

    // Only `/work` is shortened, and only where a path starts.
    let o = sandbox_run(&m, l, main_py("print('/work/x', 'a/work/b')\n"));
    assert_eq!(o.stdout, "x a/work/b\n");
}

#[test]
fn solutions_never_mounted() {
    // Prints what it sees as one fail line: every file under /module, and
    // whether / has anything but the sandbox's own folders.
    let lister = r#"
import json, os
seen = []
for top, dirs, files in os.walk('/module'):
    for f in files:
        seen.append(os.path.relpath(os.path.join(top, f), '/module'))
try:
    root = sorted(os.listdir('/'))
except OSError:
    root = None
print(json.dumps({"fail": json.dumps({"module": sorted(seen), "root": root, "env": [os.environ.get(k) for k in ("MODULE_DIR", "LESSON_DIR", "WORK_DIR")]})}))
"#;
    let answer_lesson = |key: &str| {
        format!("+++\nkey = \"{key}\"\nwork_area = \"answer\"\n\n[check]\ntype = \"answer\"\nexpected = \"x\"\n+++\n# {key}\n{BODY}")
    };
    let (other, l3) = (answer_lesson("other"), answer_lesson("l3"));
    let extra: [(&str, &str); 10] = [
        ("_lib/helper.py", ""),
        ("_lib/__pycache__/helper.cpython-315.pyc", ""),
        ("_data/seed.sql", ""),
        ("_art/cover.svg", ""),
        ("assets/cover.png", ""),
        ("solutions/01-c/01-l/main.py", "the answer"),
        ("01-c/02-other/lesson.md", &other),
        ("02-d/_chapter.md", "# D\n"),
        ("02-d/01-l3/lesson.md", &l3),
        ("notes.md", ""),
    ];
    let (_d, m) = fixture_module(lister, 15, &extra);
    let o = sandbox_check(&m, only_lesson(&m), main_py(""));
    assert_eq!(o.failures.len(), 1, "{o:?}");
    let seen: Value = serde_json::from_str(&o.failures[0]).unwrap();
    assert_eq!(
        seen["module"],
        serde_json::json!([
            "01-c/01-l/check.py",
            "01-c/01-l/lesson.md",
            "01-c/01-l/main.py",
            "01-c/_chapter.md",
            "_data/seed.sql",
            "_lib/helper.py"
        ])
    );
    // WASI may refuse to list `/` (there is no `/` preopen); if it lists
    // it, only the sandbox's own folders are there.
    if !seen["root"].is_null() {
        assert_eq!(
            seen["root"],
            serde_json::json!(["lib", "module", "tmp", "work"])
        );
    }
    assert_eq!(
        seen["env"],
        serde_json::json!(["/module", "/module/01-c/01-l", "/work"])
    );

    // Run sees only the learner's files.
    let l = only_lesson(&m);
    let o = sandbox_run(
        &m,
        l,
        main_py("import os\nprint(os.path.exists('/module'), sorted(os.listdir('/work')))\n"),
    );
    assert_eq!(o.stdout, "False ['main.py']\n", "{o:?}");

    // And in a bundled module: no solutions, assets, art or other lessons.
    let m = module("case-1");
    let l = m.lessons().find(|l| l.key == "as-of").unwrap();
    let exec = exec_for(shared(), &m, l, starter(l));
    let names: Vec<&str> = exec.inputs().module_names().collect();
    assert!(!names.is_empty());
    for n in &names {
        assert!(
            n.starts_with("_lib/") || n.starts_with("_data/") || n.starts_with("01-the-case/"),
            "{n} is mounted"
        );
        if let Some(rest) = n.strip_prefix("01-the-case/") {
            assert!(
                !rest.contains('/') || rest.starts_with("02-as-of/"),
                "{n} is mounted"
            );
        }
    }
}

/// A one-off program in the shared sandbox, with `files` mounted at
/// `/module`.
fn run_python(argv: &[&str], files: Vec<(String, Vec<u8>)>) -> ProcessOutput {
    let job = Job {
        argv: argv.iter().map(|a| a.to_string()).collect(),
        env: Vec::new(),
        mounts: vec![Mount {
            guest: MODULE,
            files,
            writable: false,
        }],
        deadline: Duration::from_secs(15),
    };
    rt().block_on(shared().run(job)).unwrap()
}

/// The stdlib unittest suite next to a helper (`lib`, e.g.
/// `modules/python/_lib`), in the sandbox: the helper and its tests are
/// mounted at `/module/_lib`.
fn unit_tests_in_sandbox(lib: &str, names: &[&str]) -> ProcessOutput {
    let files: Vec<(String, Vec<u8>)> = names
        .iter()
        .map(|n| {
            (
                format!("_lib/{n}"),
                fs::read(Path::new(lib).join(n)).unwrap(),
            )
        })
        .collect();
    let argv = [
        "python",
        "-I",
        "-B",
        "-m",
        "unittest",
        "discover",
        "-s",
        "/module/_lib",
        "-p",
        "test_*.py",
    ];
    run_python(&argv, files)
}

/// The same suite natively; its stderr.
fn native_unit_tests(lib: &str) -> String {
    let out = std::process::Command::new("python3")
        .args([
            "-I",
            "-B",
            "-m",
            "unittest",
            "discover",
            "-s",
            lib,
            "-p",
            "test_*.py",
        ])
        .output()
        .expect("python3 should run");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{stderr}");
    stderr
}

/// How many tests unittest's summary says it ran.
fn ran(stderr: &str) -> Option<usize> {
    stderr.lines().find_map(|l| {
        l.strip_prefix("Ran ")?
            .split(' ')
            .next()?
            .parse::<usize>()
            .ok()
    })
}

#[test]
fn checkkit_unit_tests_pass_in_sandbox() {
    let lib = "modules/python/_lib";
    let o = unit_tests_in_sandbox(
        lib,
        &[
            "checkkit.py",
            "test_checkkit.py",
            "runkit.py",
            "test_runkit.py",
        ],
    );
    assert_eq!(o.exit_code, Some(0), "{o:?}");
    // One test is skipped on WASI only: it needs a process of its own.
    assert!(
        o.stderr.trim_end().ends_with("OK (skipped=1)"),
        "{}",
        o.stderr
    );
    let in_sandbox = ran(&o.stderr).expect("unittest's summary");
    let native = native_unit_tests(lib);
    assert!(native.trim_end().ends_with("OK"), "{native}");
    assert_eq!(ran(&native), Some(in_sandbox), "{native}\n{}", o.stderr);
}

#[test]
fn sqlcheck_unit_tests_pass_in_sandbox() {
    require_sqlite("sqlcheck_unit_tests_pass_in_sandbox");
    let lib = "modules/sql/_lib";
    let o = unit_tests_in_sandbox(lib, &["sqlcheck.py", "test_sqlcheck.py"]);
    assert_eq!(o.exit_code, Some(0), "{o:?}");
    // MainQuery runs sqlcheck in a subprocess, which WASI doesn't have, so
    // its 3 tests skip there, as does StateCheck's main_state test. The
    // lessons' own checks run main_query and main_state in the sandbox end
    // to end.
    assert!(
        o.stderr.trim_end().ends_with("OK (skipped=4)"),
        "{}",
        o.stderr
    );
    let in_sandbox = ran(&o.stderr).expect("unittest's summary");
    let native = native_unit_tests(lib);
    assert!(native.trim_end().ends_with("OK"), "{native}");
    assert_eq!(ran(&native), Some(in_sandbox), "{native}\n{}", o.stderr);
}

/// U1: our runtime's `_sqlite3` and the SQLite it was built with.
#[test]
fn sqlite3_in_sandbox() {
    require_sqlite("sqlite3_in_sandbox");
    let o = run_python(
        &[
            "python",
            "-c",
            "import _sqlite3, sqlite3; print(sqlite3.sqlite_version)",
        ],
        Vec::new(),
    );
    assert_eq!(o.exit_code, Some(0), "{o:?}");
    assert_eq!(o.stdout, "3.54.1\n", "{o:?}");
}

/// The 50-run timing in Task 4b's report: `print(1)`, and the cafe seed
/// plus a JOIN/GROUP BY query. Run it with
/// `cargo test --release --features sandbox --test sandbox_checks -- --ignored --nocapture timing`.
#[test]
#[ignore = "timing, not a check: run by hand"]
fn timing_print_and_cafe_query() {
    require_sqlite("timing_print_and_cafe_query");
    const QUERY: &str = "import sqlite3\n\
        db = sqlite3.connect(':memory:')\n\
        db.executescript(open('/module/_data/cafe.sql').read())\n\
        print(db.execute('SELECT i.category, SUM(o.quantity * i.price) FROM orders o \
        JOIN items i ON i.item_id = o.item_id GROUP BY i.category ORDER BY 2 DESC').fetchall())\n";
    let cafe = fs::read("modules/sql/_data/cafe.sql").unwrap();
    let cases = [
        ("print(1)", "print(1)", Vec::new()),
        (
            "cafe seed + JOIN/GROUP BY",
            QUERY,
            vec![("_data/cafe.sql".to_string(), cafe)],
        ),
    ];
    // One warm-up run so the timings start from a compiled module.
    run_python(&["python", "-c", "pass"], Vec::new());
    for (name, code, files) in cases {
        let mut ms: Vec<f64> = (0..50)
            .map(|_| {
                let t = std::time::Instant::now();
                let o = run_python(&["python", "-c", code], files.clone());
                assert_eq!(o.exit_code, Some(0), "{o:?}");
                t.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        ms.sort_by(f64::total_cmp);
        eprintln!(
            "{name}: p50 {:.1} ms, p95 {:.1} ms ({:?})",
            ms[24],
            ms[47],
            runtime()
        );
    }
}

/// The standard-library modules our runtime lacks, as docs/AUTHORING.md §10
/// lists them: no zlib, bz2 or lzma, and no `_decimal`, so `decimal` runs
/// on `_pydecimal` (same results).
#[test]
fn missing_modules_in_sandbox() {
    let code = "import importlib, sys\n\
        for m in ('zlib', 'bz2', 'lzma', '_decimal'):\n    \
            try:\n        importlib.import_module(m)\n        print(m, 'present')\n    \
            except ModuleNotFoundError:\n        print(m, 'missing')\n\
        import decimal\n\
        print('_pydecimal' in sys.modules, decimal.Decimal('1.10') + decimal.Decimal('2.205'))\n";
    let o = run_python(&["python", "-c", code], Vec::new());
    assert_eq!(o.exit_code, Some(0), "{o:?}");
    assert_eq!(
        o.stdout, "zlib missing\nbz2 missing\nlzma missing\n_decimal missing\nTrue 3.305\n",
        "{o:?}"
    );
}

/// What Security practitioner's cryptography lessons depend on (its plan's
/// capability check C2): `hashlib` offers exactly the 14 algorithms Python
/// guarantees, with no OpenSSL-only ones; `pbkdf2_hmac` and `scrypt` are
/// absent (so those lessons ship `kdf.py`), as are `ssl` and `_hashlib`; and
/// `hmac.compare_digest` and `secrets` work. A runtime rebuild that changes
/// any of this fails here, before a lesson does.
#[test]
fn crypto_in_sandbox() {
    let code = "import hashlib, hmac, importlib, secrets\n\
        print(' '.join(sorted(hashlib.algorithms_available)))\n\
        print(hashlib.algorithms_available == hashlib.algorithms_guaranteed)\n\
        print(hasattr(hashlib, 'pbkdf2_hmac'), hasattr(hashlib, 'scrypt'))\n\
        for m in ('ssl', '_ssl', '_hashlib'):\n    \
            try:\n        importlib.import_module(m)\n        print(m, 'present')\n    \
            except ModuleNotFoundError:\n        print(m, 'missing')\n\
        print(hmac.compare_digest('ab', 'ab'), len(secrets.token_hex(16)))\n";
    let o = run_python(&["python", "-c", code], Vec::new());
    assert_eq!(o.exit_code, Some(0), "{o:?}");
    assert_eq!(
        o.stdout,
        "blake2b blake2s md5 sha1 sha224 sha256 sha384 sha3_224 sha3_256 sha3_384 sha3_512 \
         sha512 shake_128 shake_256\nTrue\nFalse False\nssl missing\n_ssl missing\n\
         _hashlib missing\nTrue 32\n",
        "{o:?}"
    );
}

/// A one-lesson module in a temporary folder: `front` is the lesson's front
/// matter, `files` its starters.
fn temp_lesson(front: &str, files: &[(&str, &str)]) -> (tempfile::TempDir, Module) {
    let root = tempfile::tempdir().unwrap();
    let ch = root.path().join("01-ch");
    let dir = ch.join("01-lesson");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        root.path().join("module.toml"),
        "id = \"tmp\"\nversion = \"1\"\ntitle = \"Tmp\"\nkind = \"tech\"\n",
    )
    .unwrap();
    fs::write(ch.join("_chapter.md"), "# Ch\n").unwrap();
    fs::write(
        dir.join("lesson.md"),
        format!(
            "+++\n{front}\n+++\n# T\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nT.\n\n## Check\n\nC.\n"
        ),
    )
    .unwrap();
    for (n, text) in files {
        fs::write(dir.join(n), text).unwrap();
    }
    let m = load_module(root.path()).unwrap();
    (root, m)
}

/// C-3: on the server a file check reads the learner's files as the
/// sandbox's executor holds them, never `ctx.work_dir` (the lesson folder,
/// with the starters).
#[test]
fn file_checks_read_the_learners_files() {
    for front in [
        "work_area = \"editor\"\neditable = [\"notes.txt\"]\n\n[check]\ntype = \"file_contains\"\nfile = \"notes.txt\"\nneedles = [\"mine\"]",
        "work_area = \"editor\"\neditable = [\"notes.txt\"]\n\n[check]\ntype = \"file_equals\"\nfile = \"notes.txt\"\nexpected = \"mine\"",
    ] {
        let (_root, m) = temp_lesson(front, &[("notes.txt", "starter\n")]);
        let l = m.lessons().next().unwrap();
        let edited = vec![("notes.txt".to_string(), b"mine\n".to_vec())];
        let o = sandbox_check(&m, l, edited);
        assert!(o.passed, "the learner's edit: {:?}", o.failures);
        let o = sandbox_check(&m, l, starter(l));
        assert!(!o.passed, "the starter passed");
        // Deleted: the starter in the lesson folder doesn't stand in.
        let o = sandbox_check(&m, l, Vec::new());
        assert_eq!(o.failures, ["notes.txt doesn't exist yet"]);
        let o = sandbox_check(&m, l, vec![("notes.txt".into(), vec![0xff, 0xfe])]);
        assert_eq!(
            o.failures,
            ["notes.txt isn't readable text (is it saved as UTF-8?)"]
        );
    }
}

/// C-2: a `command` check and a `[run] cmd` never start a program through
/// the server's executor, even in a build that has the local app's (the
/// gate keeps such lessons off the server; this is the second lock).
#[test]
fn host_commands_never_run_through_the_sandbox() {
    let marker = tempfile::tempdir().unwrap();
    let touched = marker.path().join("ran");
    let cmd = format!(
        "[\"sh\", \"-c\", \"touch '{}'\"]",
        touched.display().to_string().replace('\\', "/")
    );
    let front = format!(
        "work_area = \"editor\"\neditable = [\"main.py\"]\n\n[check]\ntype = \"command\"\nrun = {cmd}\n\n[run]\ncmd = {cmd}"
    );
    let (_root, m) = temp_lesson(&front, &[("main.py", "print(1)\n")]);
    let l = m.lessons().next().unwrap();
    let o = sandbox_check(&m, l, starter(l));
    assert_eq!(o.failures, ["Do this in the local app"]);
    let exec = exec_for(shared(), &m, l, starter(l));
    let spec = l.run.as_ref().unwrap();
    let run = with_context_exec(&m, l, &l.dir, None, None, &exec, |ctx| {
        run_button(spec, ctx)
    })
    .unwrap();
    assert_eq!(run.unwrap_err(), "Do this in the local app");
    assert!(!touched.exists(), "a host program ran");
    // The local app's executor still runs it.
    #[cfg(feature = "local")]
    {
        let work = tempfile::tempdir().unwrap();
        let o = trainer::validate::run_in_with(
            &m,
            l,
            work.path(),
            None,
            None,
            trainer::check::exec::default_exec(),
        );
        assert!(o.passed, "{:?}", o.failures);
        assert!(touched.exists());
    }
}

/// Task 8: `trainer validate --sandbox` runs code-running checks in the
/// sandbox, as the server does, in a build with or without the local app.
/// A solution that fails there, or a starter that passes, is a problem.
#[test]
fn validate_in_sandbox_runs_checks_there() {
    let check = "import json, os\n\
        text = open(os.path.join(os.environ['WORK_DIR'], 'main.py')).read()\n\
        if 'done' not in text:\n    print(json.dumps({'fail': 'not done yet'}))\n";
    let (d, m) = fixture_module(
        check,
        15,
        &[("solutions/01-c/01-l/main.py", "print('done')\n")],
    );
    let _rt = rt().enter();
    // The fixture's one lesson isn't a project; that's all validate says.
    let checks = |r: &trainer::validate::ValidationReport| -> Vec<String> {
        r.diagnostics
            .iter()
            .map(|d| d.message.clone())
            .filter(|m| !m.contains("must be a project"))
            .collect()
    };
    let r = trainer::validate::validate_module_sandbox(&m.root, shared());
    assert!(checks(&r).is_empty(), "{:?}", r.diagnostics);
    assert!(r.notes.is_empty(), "{:?}", r.notes);

    fs::write(
        d.path().join("solutions/01-c/01-l/main.py"),
        "print('nope')\n",
    )
    .unwrap();
    fs::write(d.path().join("01-c/01-l/main.py"), "print('done')\n").unwrap();
    let r = trainer::validate::validate_module_sandbox(&m.root, shared());
    assert_eq!(
        checks(&r),
        [
            "starter already passes — the check can't tell done from not done",
            "solution fails: not done yet"
        ]
    );
}

/// Phase 20: a lesson's should-fail answers run in the sandbox too, and
/// one the check accepts is a problem.
#[test]
fn validate_in_sandbox_runs_should_fail_answers() {
    let check = "import json, os\n\
        text = open(os.path.join(os.environ['WORK_DIR'], 'main.py')).read()\n\
        if 'done' not in text:\n    print(json.dumps({'fail': 'not done yet'}))\n";
    let list = "[[fail]]\nwhy = \"prints nothing\"\nfiles = { \"main.py\" = \"pass\\n\" }\nmessage = \"not done\"\n";
    let (d, m) = fixture_module(
        check,
        15,
        &[
            ("solutions/01-c/01-l/main.py", "print('done')\n"),
            ("solutions/01-c/01-l.should-fail.toml", list),
        ],
    );
    let _rt = rt().enter();
    let checks = |r: &trainer::validate::ValidationReport| -> Vec<String> {
        r.diagnostics
            .iter()
            .map(|d| d.message.clone())
            .filter(|m| !m.contains("must be a project"))
            .collect()
    };
    let r = trainer::validate::validate_module_sandbox(&m.root, shared());
    assert!(checks(&r).is_empty(), "{:?}", r.diagnostics);
    assert_eq!(r.should_fail_checked, 1);

    fs::write(
        d.path().join("solutions/01-c/01-l.should-fail.toml"),
        list.replace("pass\\n", "print('done')\\n"),
    )
    .unwrap();
    let r = trainer::validate::validate_module_sandbox(&m.root, shared());
    assert_eq!(
        checks(&r),
        ["should-fail answer \"prints nothing\" passes — the check accepts it"]
    );
}

/// Task 8: the CLI, on a module whose lessons use a terminal: each skipped
/// lesson is named, and the module is still ok.
#[test]
fn validate_sandbox_cli_names_skipped_lessons() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trainer"))
        .args(["validate", "--sandbox", "--sandbox-runtime"])
        .arg(runtime_dir())
        .args(["modules/vim", "modules/python"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        lines,
        [
            "note: vim: tidy-the-file skipped in the sandbox: this lesson uses a terminal on your computer",
            "note: vim: tidy-the-config skipped in the sandbox: this lesson uses a terminal on your computer",
            "note: vim: packing-list skipped in the sandbox: this lesson uses a terminal on your computer",
            "note: vim: rename-the-variable skipped in the sandbox: this lesson uses a terminal on your computer",
            "note: vim: csv-to-sql skipped in the sandbox: this lesson uses a terminal on your computer",
            "note: vim: move-the-section skipped in the sandbox: this lesson uses a terminal on your computer",
            "note: vim: tidy-the-settings skipped in the sandbox: this lesson uses a terminal on your computer",
            "ok: vim — 61 lessons",
            "ok: python — 114 lessons, 5 should-fail answers",
        ]
    );
}
