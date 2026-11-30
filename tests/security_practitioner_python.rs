//! Security Practitioner's Python editor lessons, and its SQL ones (part 3's
//! `sql_rows` lessons, from chapter 14), graded where they really run: the
//! server's sandbox (course plan sections 2 and 31, item 4). The
//! CLI's `trainer check` runs a `python` check with the host's Python, which
//! has `hashlib.pbkdf2_hmac` and `ssl`, so it alone proves nothing about the
//! sandbox.
//!
//! - Every Python lesson's solution passes in the sandbox (every goal,
//!   stretch goals included) and its starter fails; with the `local`
//!   feature, natively too, with the same verdicts.
//! - Each lesson's mistake variants (`tests/fixtures_sp_variants/<key>.toml`)
//!   get the verdict they list, with a message holding the listed text, in
//!   the sandbox and natively.
//! - `kdf.py`, the course's pure-Python PBKDF2, gives the bytes of the host's
//!   `hashlib.pbkdf2_hmac("sha256", …)` at 1, 1,000 and 10,000 iterations,
//!   and every copy of it is the same file.
//! - The fixtures match `tools/fixtures/security-practitioner/gen.py`.
//!
//! A variants file:
//!
//! ```toml
//! [[variant]]
//! name = "pbkdf2_hmac called"       # what the variant is
//! verdict = "fail"                  # or "pass": every required goal passes
//! message = "has no hashlib.pbkdf2_hmac"  # a fail: some message holds this
//! stretch = "fail"                  # optional, projects: the stretch goal's verdict
//! main = '''…'''                    # the lesson's first editable file in full
//!                                   # (main.py, sshd_config, or a lesson's
//!                                   # .sql file), or:
//! replace = [["old", "new"]]        # edits to the solution's copy of it, each found once
//! kdf = '''…'''                     # optional: kdf.py in full
//! sandbox_only = true               # optional: not graded natively (the host's
//!                                   # Python has pbkdf2_hmac, so a call the code
//!                                   # hides from the check passes there)
//! alone = true                      # optional: graded with nothing else in the
//!                                   # sandbox (a check near its 20 s budget, which
//!                                   # waits for slots and CPU would eat)
//! ```
//!
//! A project's messages read `<goal>: <message>`, stretch goals included.
#![cfg(feature = "sandbox")]

use std::collections::BTreeSet;
use std::fs;
use std::process::Command;
use std::sync::RwLock;
use std::time::{Duration, Instant};

use serde::Deserialize;
use trainer::check::CheckOutcome;
use trainer::module::{Lesson, Module, WorkArea};

#[path = "support/runtime.rs"]
mod support;

#[path = "support/lessons.rs"]
mod lessons;
use lessons::{
    has_python, has_sql_rows, modules, par, sandbox_check, solution, starter, with_file, Files,
};

const DIR: &str = "tests/fixtures_sp_variants";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VariantsFile {
    variant: Vec<Variant>,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Variant {
    name: String,
    verdict: String,
    message: Option<String>,
    stretch: Option<String>,
    main: Option<String>,
    replace: Option<Vec<(String, String)>>,
    kdf: Option<String>,
    #[serde(default)]
    #[cfg_attr(not(feature = "local"), allow(dead_code))]
    sandbox_only: bool,
    #[serde(default)]
    alone: bool,
}

/// Every sandbox check here holds this for reading; an `alone` variant
/// holds it for writing, so it runs with the sandbox to itself. The goals'
/// 20 s budget counts time spent waiting for a slot, and this file's tests
/// run side by side on the same four slots.
static TURN: RwLock<()> = RwLock::new(());

fn shared_check(m: &Module, l: &Lesson, work: Files) -> CheckOutcome {
    let _turn = TURN.read().unwrap_or_else(|e| e.into_inner());
    sandbox_check(m, l, work)
}

fn sp_modules() -> Vec<Module> {
    modules()
        .into_iter()
        .filter(|m| m.id.starts_with("security-practitioner-"))
        .collect()
}

/// Every lesson whose check runs Python or a `sql_rows` query: the editor
/// lessons.
fn editor_lessons(m: &Module) -> Vec<&Lesson> {
    m.lessons()
        .filter(|l| has_python(&l.check) || has_sql_rows(&l.check))
        .collect()
}

fn variants(key: &str) -> Vec<Variant> {
    let path = format!("{DIR}/{key}.toml");
    let text = fs::read_to_string(&path).unwrap_or_else(|_| panic!("{path} is missing"));
    let f: VariantsFile = toml::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
    f.variant
}

/// The learner's files for a variant: the solution with its first editable
/// file (main.py, or sshd_config), and kdf.py, replaced or edited.
fn variant_files(m: &Module, l: &Lesson, v: &Variant) -> Files {
    let sol = solution(m, l);
    let target = l.editable[0].as_str();
    let main = match (&v.main, &v.replace) {
        (Some(text), None) => text.clone(),
        (None, Some(edits)) => {
            let (_, bytes) = sol.iter().find(|(n, _)| n == target).unwrap();
            let mut text = String::from_utf8(bytes.clone()).unwrap();
            for (old, new) in edits {
                assert_eq!(
                    text.matches(old.as_str()).count(),
                    1,
                    "{} {:?}: {old:?} should be in the solution's {target} once",
                    l.key,
                    v.name
                );
                text = text.replacen(old.as_str(), new, 1);
            }
            text
        }
        _ => panic!("{} {:?}: give main or replace, not both", l.key, v.name),
    };
    let mut files = with_file(&sol, target, &main);
    if let Some(kdf) = &v.kdf {
        assert!(
            l.editable.iter().any(|e| e == "kdf.py"),
            "{}: no kdf.py",
            l.key
        );
        files = with_file(&files, "kdf.py", kdf);
    }
    files
}

/// Every message, `<goal>: <message>` for a project's goals.
fn messages(o: &CheckOutcome) -> Vec<String> {
    match &o.criteria {
        Some(goals) => goals
            .iter()
            .flat_map(|c| c.failures.iter().map(|f| format!("{}: {f}", c.name)))
            .collect(),
        None => o.failures.clone(),
    }
}

/// The stretch goals' verdicts.
fn stretch(o: &CheckOutcome) -> Vec<bool> {
    o.criteria
        .as_deref()
        .unwrap_or_default()
        .iter()
        .filter(|c| c.optional)
        .map(|c| c.passed)
        .collect()
}

/// What's wrong with `o` for `v`, if anything.
fn judge(v: &Variant, o: &CheckOutcome) -> Option<String> {
    let msgs = messages(o);
    let want_pass = match v.verdict.as_str() {
        "pass" => true,
        "fail" => false,
        other => return Some(format!("verdict {other:?} isn't pass or fail")),
    };
    if o.passed != want_pass {
        return Some(format!("expected {}, got {msgs:?}", v.verdict));
    }
    if let Some(sub) = &v.message {
        if !msgs.iter().any(|m| m.contains(sub.as_str())) {
            return Some(format!("no message contains {sub:?}: {msgs:?}"));
        }
    }
    if let Some(s) = &v.stretch {
        if stretch(o) != [s == "pass"] {
            return Some(format!("stretch should {s}: {msgs:?}"));
        }
    }
    None
}

/// The editor lessons are the plan's six Python lessons of part 1's chapter 2
/// and two of its chapter 3, part 3's two sshd_config lessons and its two
/// function lessons (validate-with-regex and luhn-check), and its three SQL
/// lessons (asset-inventory, triage-findings and the remediation-queue
/// project), and its identity chapter's three Python lessons (decode-a-token,
/// totp and breached-password-check) and two SQL lessons (access-review-query
/// and the quarterly-access-audit project), and part 4's hash-the-evidence,
/// and each has variants: another correct answer and at least three
/// mistakes, every mistake naming its message.
#[test]
fn every_sp_python_lesson_has_variants() {
    let ms = sp_modules();
    let ls: Vec<&Lesson> = ms.iter().flat_map(editor_lessons).collect();
    let keys: Vec<&str> = ls.iter().map(|l| l.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "hash-a-message",
            "hash-the-files",
            "salt-and-hash",
            "stretch-the-store",
            "hmac-a-message",
            "password-store",
            "diffie-hellman",
            "digital-signatures",
            "harden-sshd",
            "harden-the-dock-server",
            "validate-with-regex",
            "luhn-check",
            "asset-inventory",
            "triage-findings",
            "remediation-queue",
            "decode-a-token",
            "totp",
            "breached-password-check",
            "access-review-query",
            "quarterly-access-audit",
            "hash-the-evidence"
        ]
    );
    assert!(ls.iter().all(|l| l.work_area == WorkArea::Editor));
    assert!(ls.iter().all(|l| l.editable[0] == "main.py"
        || l.editable == ["sshd_config"]
        || l.editable[0].ends_with(".sql")));
    let files: BTreeSet<String> = fs::read_dir(DIR)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .map(|n| {
            n.strip_suffix(".toml")
                .expect("only .toml files")
                .to_string()
        })
        .collect();
    let keys: BTreeSet<String> = keys.iter().map(|k| k.to_string()).collect();
    assert_eq!(files, keys, "one variants file per Python lesson");
    for key in &keys {
        let vs = variants(key);
        assert!(
            vs.iter().any(|v| v.verdict == "pass"),
            "{key}: no passing variant"
        );
        assert!(
            vs.iter().filter(|v| v.verdict == "fail").count() >= 3,
            "{key}: fewer than three mistakes"
        );
        assert!(
            vs.iter().all(|v| v.message.is_some()
                == (v.verdict == "fail" || v.stretch.as_deref() == Some("fail"))),
            "{key}: each fail (or failed stretch goal) names a message, and only those do"
        );
    }
}

/// Every solution passes in the sandbox, every goal and stretch goal
/// included, and every starter fails; natively the same. The slowest checks
/// are printed: the sandbox's budget is 15 s for a check and 20 s for a
/// project's goals together.
#[test]
fn sp_python_lessons_in_the_sandbox() {
    let ms = sp_modules();
    let ls: Vec<(&Module, &Lesson)> = ms
        .iter()
        .flat_map(|m| editor_lessons(m).into_iter().map(move |l| (m, l)))
        .collect();
    assert_eq!(ls.len(), 21);
    let results = par(&ls, |&(m, l)| {
        let sol = shared_check(m, l, solution(m, l));
        let start = shared_check(m, l, starter(l));
        #[cfg(feature = "local")]
        let native = Some((
            lessons::native_check(m, l, &solution(m, l)),
            lessons::native_check(m, l, &starter(l)),
        ));
        #[cfg(not(feature = "local"))]
        let native: Option<(CheckOutcome, CheckOutcome)> = None;
        (sol, start, native)
    });
    // Timed one at a time, once the sandbox is warm, so the figures aren't
    // the first run's start-up or four checks sharing the machine.
    let timings: Vec<(Duration, &str)> = ls
        .iter()
        .map(|&(m, l)| {
            let started = Instant::now();
            shared_check(m, l, solution(m, l));
            (started.elapsed(), l.key.as_str())
        })
        .collect();
    let mut problems = Vec::new();
    for ((_, l), (sol, start, native)) in ls.iter().zip(&results) {
        if !sol.passed || stretch(sol).contains(&false) {
            problems.push(format!(
                "{}: the solution failed in the sandbox: {:?}",
                l.key,
                messages(sol)
            ));
        }
        if start.passed {
            problems.push(format!("{}: the starter passed in the sandbox", l.key));
        }
        if let Some((nsol, nstart)) = native {
            if !nsol.passed || stretch(nsol).contains(&false) {
                problems.push(format!(
                    "{}: the solution failed natively: {:?}",
                    l.key,
                    messages(nsol)
                ));
            }
            if nstart.passed {
                problems.push(format!("{}: the starter passed natively", l.key));
            }
        }
    }
    let mut timings = timings;
    timings.sort();
    timings.reverse();
    eprintln!("sandbox check times for the solutions, slowest first: {timings:?}");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn sp_python_variants_in_the_sandbox() {
    let ms = sp_modules();
    let mut inputs: Vec<(&Module, &Lesson, Variant)> = Vec::new();
    for m in &ms {
        for l in editor_lessons(m) {
            for v in variants(&l.key) {
                inputs.push((m, l, v));
            }
        }
    }
    let grade = |(m, l, v): &(&Module, &Lesson, Variant)| {
        let files = variant_files(m, l, v);
        let started = Instant::now();
        let sandbox = if v.alone {
            let _turn = TURN.write().unwrap_or_else(|e| e.into_inner());
            sandbox_check(m, l, files.clone())
        } else {
            shared_check(m, l, files.clone())
        };
        let took = started.elapsed();
        #[cfg(feature = "local")]
        let native = (!v.sandbox_only).then(|| lessons::native_check(m, l, &files));
        #[cfg(not(feature = "local"))]
        let native: Option<CheckOutcome> = None;
        (sandbox, native, took)
    };
    // The others four at a time, then each `alone` variant by itself.
    let mut results = par(&inputs, |i| (!i.2.alone).then(|| grade(i)));
    for (i, r) in inputs.iter().zip(results.iter_mut()) {
        if r.is_none() {
            *r = Some(grade(i));
        }
    }
    let results: Vec<_> = results.into_iter().map(Option::unwrap).collect();
    let mut problems = Vec::new();
    let mut slowest = (Duration::ZERO, String::new());
    for ((_, l, v), (sandbox, native, took)) in inputs.iter().zip(&results) {
        if *took > slowest.0 {
            slowest = (*took, format!("{} {:?}", l.key, v.name));
        }
        if let Some(p) = judge(v, sandbox) {
            problems.push(format!("{} {:?} (sandbox): {p}", l.key, v.name));
        }
        if let Some(native) = native {
            if let Some(p) = judge(v, native) {
                problems.push(format!("{} {:?} (native): {p}", l.key, v.name));
            }
        }
    }
    eprintln!(
        "{} variants; slowest in the sandbox: {:?}",
        inputs.len(),
        slowest
    );
    assert!(
        problems.is_empty(),
        "{} of {} variants:\n{}",
        problems.len(),
        inputs.len(),
        problems.join("\n")
    );
}

/// The two `kdf.py` starters are one file, and it gives the bytes of the
/// host's `hashlib.pbkdf2_hmac("sha256", …)` (course plan section 2, point 2;
/// controller ruling 3): text and bytes inputs, an empty password, a long
/// salt, at 1, 1,000 and 10,000 iterations.
#[test]
fn kdf_matches_hashlib_pbkdf2_hmac() {
    let copies: Vec<String> = sp_modules()
        .iter()
        .flat_map(|m| m.lessons().map(move |l| (m, l)))
        .filter(|(_, l)| l.editable.iter().any(|e| e == "kdf.py"))
        .map(|(_, l)| l.dir.join("kdf.py").display().to_string())
        .collect();
    assert_eq!(copies.len(), 2, "stretch-the-store and password-store");
    let first = fs::read(&copies[0]).unwrap();
    assert!(fs::read(&copies[1]).unwrap() == first, "{copies:?} differ");
    let code = r#"
import hashlib, importlib.util, sys
spec = importlib.util.spec_from_file_location("kdf", sys.argv[1])
kdf = importlib.util.module_from_spec(spec)
spec.loader.exec_module(kdf)
cases = [("granite-willow-35", "00112233445566778899aabbccddeeff"), (b"bytes pw", b"\x00\xffsalt"),
         ("", "s"), ("Café crème", "x" * 100)]
n = 0
for pw, salt in cases:
    for iterations in (1, 1000, 10000):
        b = lambda v: v.encode() if isinstance(v, str) else v
        want = hashlib.pbkdf2_hmac("sha256", b(pw), b(salt), iterations)
        got = kdf.pbkdf2_sha256(pw, salt, iterations)
        assert got == want, (pw, salt, iterations, got.hex(), want.hex())
        n += 1
try:
    kdf.pbkdf2_sha256("a", "b", 0)
except ValueError:
    n += 1
print(n)
"#;
    let out = Command::new("python3")
        .args(["-I", "-B", "-c", code, &copies[0]])
        .output()
        .expect("python3 should run");
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "13");
}

/// The committed fixtures (firmware, manifest, kdf.py, store.txt) are what
/// the seeded generator writes: a hand edit fails here.
#[test]
fn fixtures_match_the_generator() {
    let out = Command::new("python3")
        .args([
            "-I",
            "-B",
            "tools/fixtures/security-practitioner/gen.py",
            "--check",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 should run");
    assert!(
        out.status.success(),
        "run python3 tools/fixtures/security-practitioner/gen.py to regenerate, then review the diff:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
