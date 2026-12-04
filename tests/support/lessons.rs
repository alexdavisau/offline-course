//! What the sandbox tests share: the bundled modules, a lesson's learner
//! files as the server holds them (bytes, never a host folder), the shared
//! sandbox and its async runtime, and a check run either way.
//!
//! The including test names the runtime rule `support`
//! (`#[path = "support/runtime.rs"] mod support;`), as every sandbox test
//! does; this module reads the runtime folder through it.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
#[cfg(feature = "sandbox")]
use std::sync::{Arc, OnceLock};

use trainer::check::{CheckOutcome, CheckSpec};
use trainer::module::{load_module, Lesson, Module};
#[cfg(feature = "sandbox")]
use trainer::sandbox::{LessonInputs, Sandbox, SandboxConfig, SandboxExec};
use trainer::validate::run_in_with;

/// A learner's files: each relative name with its bytes.
pub type Files = Vec<(String, Vec<u8>)>;

/// The tests' scratch folders are ordinary folders, not a sized tmpfs.
#[cfg(feature = "sandbox")]
pub fn dev_cfg(scratch: &Path) -> SandboxConfig {
    let mut cfg = SandboxConfig::new(crate::support::runtime_dir(), scratch);
    cfg.dev_scratch = true;
    cfg
}

#[cfg(feature = "sandbox")]
pub fn rt() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap()
    })
}

#[cfg(feature = "sandbox")]
struct Shared {
    sandbox: Arc<Sandbox>,
    _scratch: tempfile::TempDir,
}

/// The sandbox the tests share: 4 slots, with a long slot wait (see below).
#[cfg(feature = "sandbox")]
pub fn shared() -> &'static Arc<Sandbox> {
    static S: OnceLock<Shared> = OnceLock::new();
    &S.get_or_init(|| {
        let scratch = tempfile::tempdir().unwrap();
        let mut cfg = dev_cfg(scratch.path());
        // Several tests in one binary sweep every bundled lesson through these
        // 4 slots at once; on a loaded machine the server's 10 s default reads
        // as "server is busy". The tests check verdicts, not queueing.
        cfg.slot_wait = std::time::Duration::from_secs(120);
        let sandbox = Sandbox::new(cfg).unwrap();
        Shared {
            sandbox,
            _scratch: scratch,
        }
    })
    .sandbox
}

/// Every bundled module, in folder order.
pub fn modules() -> Vec<Module> {
    let mut dirs: Vec<PathBuf> = fs::read_dir("modules")
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("module.toml").is_file())
        .collect();
    dirs.sort();
    dirs.iter().map(|d| load_module(d).unwrap()).collect()
}

pub fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else if e.file_name() != ".removed" {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

/// The learner's files at the start: the lesson's editable starters.
pub fn starter(l: &Lesson) -> Files {
    l.editable
        .iter()
        .filter_map(|n| fs::read(l.dir.join(n)).ok().map(|b| (n.clone(), b)))
        .collect()
}

/// The learner's files once the lesson is done: the starters overlaid by
/// the solution folder, less what its `.removed` lists. Only editable files,
/// as the server stores them.
pub fn solution(m: &Module, l: &Lesson) -> Files {
    let d = tempfile::tempdir().unwrap();
    for (n, b) in starter(l) {
        let p = d.path().join(n);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, b).unwrap();
    }
    let sol = m
        .root
        .join("solutions")
        .join(&l.chapter_dir)
        .join(&l.lesson_dir);
    copy_dir(&sol, d.path());
    if let Ok(text) = fs::read_to_string(sol.join(".removed")) {
        for line in text.lines().map(str::trim) {
            if !line.is_empty() && !line.starts_with('#') {
                let _ = fs::remove_file(d.path().join(line));
            }
        }
    }
    l.editable
        .iter()
        .filter_map(|n| fs::read(d.path().join(n)).ok().map(|b| (n.clone(), b)))
        .collect()
}

/// The learner's files with `file` replaced by `text` (or added).
pub fn with_file(work: &[(String, Vec<u8>)], file: &str, text: &str) -> Files {
    let mut out: Files = work.iter().filter(|(n, _)| n != file).cloned().collect();
    out.push((file.to_string(), text.as_bytes().to_vec()));
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// The `python` checks' scripts in a lesson's check, criteria goals included.
pub fn scripts(spec: &CheckSpec) -> Vec<&str> {
    match spec {
        CheckSpec::Python { script, .. } => vec![script.as_str()],
        CheckSpec::Criteria { items } => items.iter().flat_map(|i| scripts(&i.check)).collect(),
        _ => vec![],
    }
}

/// The `python` checks' argument lists, criteria goals included.
pub fn python_args(spec: &CheckSpec) -> Vec<&[String]> {
    match spec {
        CheckSpec::Python { args, .. } => vec![args.as_slice()],
        CheckSpec::Criteria { items } => items.iter().flat_map(|i| python_args(&i.check)).collect(),
        _ => vec![],
    }
}

pub fn has_sql_rows(spec: &CheckSpec) -> bool {
    match spec {
        CheckSpec::SqlRows { .. } => true,
        CheckSpec::Criteria { items } => items.iter().any(|i| has_sql_rows(&i.check)),
        _ => false,
    }
}

pub fn has_python(spec: &CheckSpec) -> bool {
    !scripts(spec).is_empty()
}

/// The lesson's check through the sandbox `sb`, as the server runs it: on
/// a blocking thread, with the lesson folder standing in as the work dir.
#[cfg(feature = "sandbox")]
pub fn check_with(sb: &Arc<Sandbox>, m: &Module, l: &Lesson, work: Files) -> CheckOutcome {
    let exec = SandboxExec::new(sb.clone(), LessonInputs::new(m, l, work).unwrap());
    let _rt = rt().enter();
    run_in_with(m, l, &l.dir, None, Some(&[]), &exec)
}

/// The lesson's check through the shared sandbox.
#[cfg(feature = "sandbox")]
pub fn sandbox_check(m: &Module, l: &Lesson, work: Files) -> CheckOutcome {
    check_with(shared(), m, l, work)
}

/// A real working copy holding `work`.
pub fn work_dir(work: &[(String, Vec<u8>)]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    for (n, b) in work {
        let p = d.path().join(n);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, b).unwrap();
    }
    d
}

/// The same check, natively (`NativeExec`), on a real working copy, with
/// the same answer arguments as [`check_with`].
#[cfg(feature = "local")]
pub fn native_check(m: &Module, l: &Lesson, work: &[(String, Vec<u8>)]) -> CheckOutcome {
    let d = work_dir(work);
    run_in_with(
        m,
        l,
        d.path(),
        None,
        Some(&[]),
        &trainer::check::exec::NativeExec,
    )
}

/// Runs `f` over `items` on 4 threads (the sandbox's slots), in order.
pub fn par<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = Mutex::new(0usize);
    let out: Mutex<Vec<(usize, R)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let i = {
                    let mut n = next.lock().unwrap();
                    *n += 1;
                    *n - 1
                };
                let Some(item) = items.get(i) else { break };
                let r = f(item);
                out.lock().unwrap().push((i, r));
            });
        }
    });
    let mut out = out.into_inner().unwrap();
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, r)| r).collect()
}
