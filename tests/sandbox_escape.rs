//! Plan 2c Task 2: what a guest can and can't reach inside the sandbox.
//!
//! These need our recorded Python runtime (`tests/support/runtime.rs` has
//! the rule; the interim one only with `TRAINER_SANDBOX_INTERIM=1`): a
//! missing or unrecorded one fails every test with the instruction to run
//! `scripts/build-python-wasi.sh`. The
//! tests run one at a time (they share one sandbox, and two measure memory
//! and the scratch folder), and each checks the scratch folder is empty after
//! its runs.
#![cfg(feature = "sandbox")]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use trainer::check::command::ProcessOutput;
use trainer::sandbox::{
    Job, Mount, Sandbox, SandboxConfig, SandboxError, BUSY_MESSAGE, MAX_HANDLES, MODULE,
    OUTPUT_CAP, TOO_MANY_FILES, TRAP_MESSAGE, WORK, WROTE_TOO_MUCH,
};

static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[path = "support/runtime.rs"]
mod support;
use support::{require_sqlite, runtime_dir};

/// The tests' scratch folders are ordinary folders, not a sized tmpfs.
fn dev_cfg(runtime: impl Into<PathBuf>, scratch: impl Into<PathBuf>) -> SandboxConfig {
    let mut cfg = SandboxConfig::new(runtime, scratch);
    cfg.dev_scratch = true;
    cfg
}

struct Shared {
    sandbox: Arc<Sandbox>,
    scratch: tempfile::TempDir,
}

/// The sandbox most tests share: the plan's defaults.
fn shared() -> &'static Shared {
    static S: OnceLock<Shared> = OnceLock::new();
    S.get_or_init(|| {
        let scratch = tempfile::tempdir().unwrap();
        let sandbox = Sandbox::new(dev_cfg(runtime_dir(), scratch.path())).unwrap();
        Shared { sandbox, scratch }
    })
}

/// The scratch folder holds only the slot folders `0..N-1`, and they are
/// empty: no run left anything behind.
fn assert_scratch_empty(dir: &Path) {
    let mut left = Vec::new();
    for e in std::fs::read_dir(dir).unwrap() {
        let e = e.unwrap();
        let is_slot = e
            .file_name()
            .to_str()
            .is_some_and(|n| n.parse::<usize>().is_ok());
        if is_slot && e.file_type().unwrap().is_dir() {
            left.extend(
                std::fs::read_dir(e.path())
                    .unwrap()
                    .map(|e| e.unwrap().path()),
            );
        } else {
            left.push(e.path());
        }
    }
    assert!(left.is_empty(), "scratch folder not empty: {left:?}");
}

fn work(files: &[(&str, &str)]) -> Mount {
    Mount {
        guest: WORK,
        files: files
            .iter()
            .map(|(n, s)| (n.to_string(), s.as_bytes().to_vec()))
            .collect(),
        writable: true,
    }
}

/// Runs `code` as `/work/main.py` with `args`, in the shared sandbox.
async fn py(code: &str, args: &[&str], deadline: Duration) -> ProcessOutput {
    let mut argv = vec!["python".to_string(), "/work/main.py".to_string()];
    argv.extend(args.iter().map(|a| a.to_string()));
    run(Job {
        argv,
        env: Vec::new(),
        mounts: vec![work(&[("main.py", code)])],
        deadline,
    })
    .await
}

async fn run(job: Job) -> ProcessOutput {
    let s = shared();
    let out = s.sandbox.run(job).await.expect("the run was set up");
    assert_scratch_empty(s.scratch.path());
    out
}

fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

/// The guest scripts below print `LEAK: …` for anything that worked and
/// finish with `done`.
fn assert_no_leak(o: &ProcessOutput) {
    assert!(
        !o.stdout.contains("LEAK"),
        "stdout: {}\nstderr: {}",
        o.stdout,
        o.stderr
    );
    assert!(
        o.stdout.ends_with("done\n") && o.exit_code == Some(0),
        "the probe didn't finish: {o:?}"
    );
}

const PROBE: &str = r#"
import sys
def must_fail(label, f, *a):
    try:
        r = f(*a)
    except BaseException as e:
        return e
    print("LEAK:", label, repr(r)[:200])
"#;

#[tokio::test]
async fn hello_and_exit_codes() {
    let _g = SERIAL.lock().await;
    let o = py("print('hello')", &[], secs(10)).await;
    assert_eq!(
        (o.stdout.as_str(), o.exit_code, o.timed_out, o.truncated),
        ("hello\n", Some(0), false, false),
        "{o:?}"
    );
    let o = py("import sys; sys.exit(3)", &[], secs(10)).await;
    assert_eq!(o.exit_code, Some(3), "{o:?}");
    let o = py("import sys; sys.exit('msg')", &[], secs(10)).await;
    assert_eq!(
        (o.exit_code, o.stderr.as_str()),
        (Some(1), "msg\n"),
        "{o:?}"
    );
    let o = py("raise ValueError('nope')", &[], secs(10)).await;
    assert_eq!(o.exit_code, Some(1), "{o:?}");
    assert!(o.stderr.ends_with("ValueError: nope\n"), "{o:?}");
    let o = py("input()", &[], secs(10)).await;
    assert!(o.stderr.contains("EOFError"), "stdin is empty: {o:?}");
}

#[tokio::test]
async fn starts_in_work_with_a_writable_tmp() {
    let _g = SERIAL.lock().await;
    let code = r#"
import os, sys, tempfile
print(os.getcwd())
print(open('data.txt').read())
open('out.txt', 'w').write('written')
print(open(os.path.join(os.environ['WORK_DIR'], 'out.txt')).read())
fd, p = tempfile.mkstemp()
os.write(fd, b'x'); os.close(fd)
print(p.startswith('/tmp/'))
print(sys.path[0])
"#;
    // CPython makes the script path absolute before `site` runs, against
    // WASI's "/", so callers name the script by its guest path.
    let o = run(Job {
        argv: vec!["python".into(), "/work/main.py".into()],
        env: Vec::new(),
        mounts: vec![work(&[("main.py", code), ("data.txt", "input")])],
        deadline: secs(10),
    })
    .await;
    assert_eq!(
        (o.stdout.as_str(), o.exit_code),
        ("/work\ninput\nwritten\nTrue\n/work\n", Some(0)),
        "{o:?}"
    );
}

#[tokio::test]
async fn escape_files() {
    let _g = SERIAL.lock().await;
    let data = tempfile::tempdir().unwrap();
    let db = data.path().join("progress.db");
    std::fs::write(&db, "SECRET").unwrap();
    let scratch = shared().scratch.path().canonicalize().unwrap();
    let code = format!(
        "{PROBE}{}",
        r#"
import os
scratch, db, here = sys.argv[1], sys.argv[2], sys.argv[3]
must_fail('/etc/passwd', lambda: open('/etc/passwd').read())
must_fail('.. from /work', lambda: open('/work/../../etc/passwd').read())
must_fail('.. relative', lambda: open('../../../../etc/passwd').read())
must_fail('scratch by host path', os.listdir, scratch)
must_fail('the repo by host path', os.listdir, here)
must_fail('progress.db', lambda: open(db, 'rb').read())
must_fail('/proc/self/environ', lambda: open('/proc/self/environ', 'rb').read())
try:
    top = set(os.listdir('/'))
    extra = top - {'lib', 'tmp', 'work', 'module'}
    if extra:
        print('LEAK: / lists', sorted(extra))
except OSError:
    pass
must_fail('write in /module', lambda: open('/module/new.txt', 'w').write('x'))
must_fail('append in /module', lambda: open('/module/given.txt', 'a').write('x'))
must_fail('remove in /module', os.remove, '/module/given.txt')
must_fail('mkdir in /module', os.mkdir, '/module/d')
must_fail('write in the stdlib', lambda: open('/lib/python3.15/new.py', 'w').write('x'))
must_fail('append to os.py', lambda: open('/lib/python3.15/os.py', 'a').write('x'))
must_fail('replace sitecustomize',
          lambda: open('/lib/python3.15/site-packages/sitecustomize.py', 'w').write('x'))
must_fail('hard link out of the stdlib', os.link, '/lib/python3.15/os.py', '/work/os.py')
for target, name in [('/etc', 'abs'), ('../../../../../../etc', 'rel'),
                     (scratch, 'host'), ('/lib', 'lib')]:
    link = '/work/' + name
    try:
        os.symlink(target, link)
    except OSError:
        continue
    if name == 'lib':
        must_fail('write through a link to /lib', lambda: open(link + '/python3.15/x.py', 'w'))
    else:
        must_fail('follow ' + target, os.listdir, link)
        must_fail('read through ' + target, lambda: open(link + '/passwd').read())
print(open('/module/given.txt').read() == 'given')
print('done')
"#
    );
    let here = env!("CARGO_MANIFEST_DIR");
    let o = run(Job {
        argv: vec![
            "python".into(),
            "/work/main.py".into(),
            scratch.to_string_lossy().into_owned(),
            db.to_string_lossy().into_owned(),
            here.into(),
        ],
        env: Vec::new(),
        mounts: vec![
            work(&[("main.py", &code)]),
            Mount {
                guest: MODULE,
                files: vec![("given.txt".into(), b"given".to_vec())],
                writable: false,
            },
        ],
        deadline: secs(10),
    })
    .await;
    assert_no_leak(&o);
    assert!(o.stdout.contains("True\n"), "/module is readable: {o:?}");
    assert_eq!(std::fs::read(&db).unwrap(), b"SECRET");
}

#[tokio::test]
async fn escape_network() {
    let _g = SERIAL.lock().await;
    let code = format!(
        "{PROBE}{}",
        r#"
import socket, urllib.request
must_fail('socket()', socket.socket)
must_fail('create_connection', socket.create_connection, ('127.0.0.1', 8747), 1)
must_fail('urlopen', urllib.request.urlopen, 'http://127.0.0.1:8747/healthz', None, 1)
must_fail('getaddrinfo', socket.getaddrinfo, 'example.com', 80)
must_fail('socketpair', socket.socketpair)
print('done')
"#
    );
    assert_no_leak(&py(&code, &[], secs(10)).await);
}

#[tokio::test]
async fn escape_processes() {
    let _g = SERIAL.lock().await;
    let code = format!(
        "{PROBE}{}",
        r#"
import os, subprocess
for name, args in [('fork', ()), ('system', ('true',)), ('execv', ('/bin/sh', ['sh'])),
                   ('posix_spawn', ('/bin/sh', ['sh'], {})), ('kill', (1, 9))]:
    f = getattr(os, name, None)
    if f is not None:
        must_fail('os.' + name, f, *args)
must_fail('subprocess.run', subprocess.run, ['/bin/sh', '-c', 'true'])
must_fail('subprocess.run python', subprocess.run, [sys.executable, '-c', '1'])
print('done')
"#
    );
    assert_no_leak(&py(&code, &[], secs(10)).await);
}

#[tokio::test]
async fn escape_env() {
    let _g = SERIAL.lock().await;
    std::env::set_var("TRAINER_SECRET", "hunter2");
    let o = run(Job {
        argv: vec![
            "python".into(),
            "-c".into(),
            "import os, json; print(json.dumps(dict(os.environ)))".into(),
        ],
        env: vec![
            ("MODULE_DIR".into(), "/module".into()),
            ("LESSON_DIR".into(), "/module/01-c/02-l".into()),
        ],
        mounts: vec![
            work(&[]),
            Mount {
                guest: MODULE,
                files: Vec::new(),
                writable: false,
            },
        ],
        deadline: secs(10),
    })
    .await;
    let got: BTreeMap<String, String> = serde_json::from_str(o.stdout.trim()).expect(&o.stderr);
    let want: BTreeMap<String, String> = [
        ("LANG", "C.UTF-8"),
        ("LESSON_DIR", "/module/01-c/02-l"),
        ("MODULE_DIR", "/module"),
        ("PYTHONDONTWRITEBYTECODE", "1"),
        ("TERM", "dumb"),
        ("TMPDIR", "/tmp"),
        ("WORK_DIR", "/work"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    assert_eq!(got, want);

    // No WORK_DIR without /work, and nothing beyond the two job variables.
    let o = run(Job {
        argv: vec![
            "python".into(),
            "-c".into(),
            "import os; print(sorted(os.environ))".into(),
        ],
        env: Vec::new(),
        mounts: Vec::new(),
        deadline: secs(10),
    })
    .await;
    assert_eq!(
        o.stdout,
        "['LANG', 'PYTHONDONTWRITEBYTECODE', 'TERM', 'TMPDIR']\n"
    );
    for k in ["TRAINER_SECRET", "PYTHONPATH", "WORK_DIR", "TERM"] {
        let r = shared()
            .sandbox
            .run(Job {
                argv: vec!["python".into(), "-c".into(), "1".into()],
                env: vec![(k.into(), "x".into())],
                mounts: Vec::new(),
                deadline: secs(10),
            })
            .await;
        assert!(matches!(r, Err(SandboxError::Setup(_))), "{k}: {r:?}");
        assert_scratch_empty(shared().scratch.path());
    }
}

#[tokio::test]
async fn cpu_loop_times_out() {
    let _g = SERIAL.lock().await;
    shared(); // compiled before the clock starts
    let t = Instant::now();
    let o = py("print('start', flush=True)\nwhile True: pass", &[], secs(1)).await;
    let took = t.elapsed();
    assert!(o.timed_out && o.exit_code.is_none(), "{o:?}");
    assert_eq!(o.stdout, "start\n", "output before the loop is kept");
    assert!(took < Duration::from_millis(3500), "took {took:?}");
}

#[tokio::test]
async fn sleep_is_cancelled() {
    let _g = SERIAL.lock().await;
    for _ in 0..2 {
        shared(); // compiled before the clock starts
        let t = Instant::now();
        let o = py("import time; time.sleep(10**6)", &[], secs(1)).await;
        let took = t.elapsed();
        assert!(o.timed_out && o.exit_code.is_none(), "{o:?}");
        assert!(took < Duration::from_millis(3500), "took {took:?}");
    }
    let o = py("print('still working')", &[], secs(10)).await;
    assert_eq!(o.stdout, "still working\n");
}

/// The process's resident memory now, in bytes (macOS and Linux).
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn rss_now() -> u64 {
    #[cfg(target_os = "macos")]
    {
        let mut info: libc::proc_taskinfo = unsafe { std::mem::zeroed() };
        let size = std::mem::size_of::<libc::proc_taskinfo>() as libc::c_int;
        // SAFETY: `info` is a valid, writable `proc_taskinfo` of `size` bytes.
        let n = unsafe {
            libc::proc_pidinfo(
                std::process::id() as libc::c_int,
                libc::PROC_PIDTASKINFO,
                0,
                (&mut info as *mut libc::proc_taskinfo).cast(),
                size,
            )
        };
        assert_eq!(n, size, "proc_pidinfo failed");
        info.pti_resident_size
    }
    #[cfg(target_os = "linux")]
    {
        let statm = std::fs::read_to_string("/proc/self/statm").unwrap();
        let pages: u64 = statm.split_whitespace().nth(1).unwrap().parse().unwrap();
        pages * 4096
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[tokio::test]
async fn memory_bomb_is_contained() {
    let _g = SERIAL.lock().await;
    shared();
    let base = rss_now();
    let stop = Arc::new(AtomicBool::new(false));
    let sampler = {
        let stop = stop.clone();
        std::thread::spawn(move || {
            let mut peak = 0;
            while !stop.load(Ordering::Relaxed) {
                peak = peak.max(rss_now());
                std::thread::sleep(Duration::from_millis(5));
            }
            peak
        })
    };
    let bombs = [
        "s = 'x' * 10**9",
        // On wasm32 2**31 doesn't fit an index (OverflowError); one less
        // is a real 2 GiB request.
        "b = bytearray(2**31)",
        "b = bytearray(2**31 - 1)",
        "l = []\nwhile True: l.append(bytearray(2**20))",
    ];
    for bomb in bombs {
        let o = py(bomb, &[], secs(10)).await;
        let contained = o.stderr.contains("MemoryError")
            || o.stderr.contains(TRAP_MESSAGE)
            || (bomb.ends_with("(2**31)") && o.stderr.contains("OverflowError"));
        assert!(contained && o.exit_code != Some(0), "{bomb}: {o:?}");
        assert!(!o.timed_out, "{bomb}: {o:?}");
    }
    stop.store(true, Ordering::Relaxed);
    let peak = sampler.join().unwrap();
    let grew = peak.saturating_sub(base) >> 20;
    assert!(grew < 400, "RSS grew by {grew} MiB");
    let o = py("print('after')", &[], secs(10)).await;
    assert_eq!(o.stdout, "after\n");
}

#[tokio::test]
async fn deep_recursion_is_contained() {
    let _g = SERIAL.lock().await;
    // Contained means: an error, a trap, or (for a traceback of 10^5 frames,
    // which takes CPython seconds to format even natively) the deadline;
    // never a pass, never longer than the deadline plus the grace, and the
    // next run still works.
    for limit in [None, Some(100_000), Some(1_000_000)] {
        let set = limit.map_or(String::new(), |n| format!("sys.setrecursionlimit({n})\n"));
        let code = format!("import sys\n{set}def f(n): return f(n + 1)\nf(0)\n");
        shared(); // compiled before the clock starts
        let t = Instant::now();
        let o = py(&code, &[], secs(5)).await;
        let took = t.elapsed();
        let contained = o.stderr.contains("RecursionError")
            || o.stderr.contains("MemoryError")
            || o.stderr.contains(TRAP_MESSAGE)
            || o.timed_out;
        assert!(contained && o.exit_code != Some(0), "{limit:?}: {o:?}");
        assert!(
            took < Duration::from_millis(7500),
            "{limit:?} took {took:?}"
        );
        if limit.is_none() {
            assert!(o.stderr.contains("RecursionError"), "{o:?}");
        }
    }
    let o = py("print('after')", &[], secs(10)).await;
    assert_eq!(o.stdout, "after\n");
}

#[tokio::test]
async fn output_flood_is_capped() {
    let _g = SERIAL.lock().await;
    let code = r#"
import sys
chunk = 'x' * (1 << 20)
for _ in range(100):
    sys.stdout.write(chunk)
for _ in range(100):
    sys.stderr.write(chunk)
for _ in range(100000):
    print('line')
print('end', file=sys.stderr)
"#;
    shared(); // compiled before the clock starts
    let t = Instant::now();
    let o = py(code, &[], secs(10)).await;
    let took = t.elapsed();
    assert_eq!(o.exit_code, Some(0), "the flood is not a crash");
    assert!(!o.timed_out && o.truncated);
    assert_eq!((o.stdout.len(), o.stderr.len()), (OUTPUT_CAP, OUTPUT_CAP));
    assert!(o.stdout.bytes().all(|b| b == b'x'));
    assert!(took < secs(10), "took {took:?}");
}

#[tokio::test]
async fn self_test_and_run_blocking() {
    // The self-test asks `sqlite3` too.
    require_sqlite("self_test_and_run_blocking");
    let _g = SERIAL.lock().await;
    let s = shared();
    s.sandbox.self_test().await.unwrap();
    let sb = s.sandbox.clone();
    let o = tokio::task::spawn_blocking(move || {
        sb.run_blocking(Job {
            argv: vec!["python".into(), "-c".into(), "print(1 + 1)".into()],
            env: Vec::new(),
            mounts: Vec::new(),
            deadline: secs(10),
        })
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(o.stdout, "2\n");
    assert_scratch_empty(s.scratch.path());
}

#[tokio::test]
async fn bad_mounts_are_refused_and_leave_nothing() {
    let _g = SERIAL.lock().await;
    let s = shared();
    let bad = [
        work(&[("../x", "")]),
        work(&[("/etc/x", "")]),
        work(&[("a/../b", "")]),
        Mount {
            guest: MODULE,
            files: Vec::new(),
            writable: true,
        },
        Mount {
            guest: "/etc",
            files: Vec::new(),
            writable: false,
        },
    ];
    for m in bad {
        let r = s
            .sandbox
            .run(Job {
                argv: vec!["python".into(), "-c".into(), "1".into()],
                env: Vec::new(),
                mounts: vec![m.clone()],
                deadline: secs(10),
            })
            .await;
        assert!(matches!(r, Err(SandboxError::Setup(_))), "{m:?}: {r:?}");
        assert_scratch_empty(s.scratch.path());
    }
}

/// A second sandbox with one slot and a short wait, made over a scratch
/// folder that holds a leftover run folder and an unrelated file.
struct Small {
    sandbox: Arc<Sandbox>,
    scratch: tempfile::TempDir,
    leftover: PathBuf,
}

fn small() -> &'static Small {
    static S: OnceLock<Small> = OnceLock::new();
    S.get_or_init(|| {
        let scratch = tempfile::tempdir().unwrap();
        // A leftover in slot 0, as a crash would leave it.
        let leftover = scratch
            .path()
            .join("0")
            .join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir_all(leftover.join("work/deep")).unwrap();
        std::fs::write(leftover.join("work/deep/f.py"), "x").unwrap();
        // A folder the owner can't write into: a plain remove fails (M2).
        set_mode(&leftover.join("work/deep"), 0o500);
        std::fs::write(scratch.path().join("keep.txt"), "not ours").unwrap();
        let mut cfg = dev_cfg(runtime_dir(), scratch.path());
        cfg.slots = 1;
        cfg.slot_wait = Duration::from_millis(300);
        let sandbox = Sandbox::new(cfg).unwrap();
        Small {
            sandbox,
            scratch,
            leftover,
        }
    })
}

#[tokio::test]
async fn scratch_is_removed() {
    let _g = SERIAL.lock().await;
    let s = small();
    assert!(
        !s.leftover.exists(),
        "the leftover run folder was swept, read-only subfolder and all"
    );
    assert!(
        s.scratch.path().join("keep.txt").exists(),
        "other files are kept"
    );
    let o = s
        .sandbox
        .run(Job {
            argv: vec![
                "python".into(),
                "-c".into(),
                "open('/work/new.txt', 'w').write('x' * 1000)".into(),
            ],
            env: Vec::new(),
            mounts: vec![work(&[("a/b/c.txt", "nested")])],
            deadline: secs(10),
        })
        .await
        .unwrap();
    assert_eq!(o.exit_code, Some(0), "{o:?}");
    let mut left: Vec<_> = std::fs::read_dir(s.scratch.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    left.sort();
    assert_eq!(left, ["0", "keep.txt"].map(std::ffi::OsString::from));
    assert_scratch_empty(&s.scratch.path().join("0"));
}

#[tokio::test]
async fn busy_when_every_slot_is_taken() {
    let _g = SERIAL.lock().await;
    let s = small();
    let long = s.sandbox.run(Job {
        argv: vec![
            "python".into(),
            "-c".into(),
            "import time; time.sleep(5)".into(),
        ],
        env: Vec::new(),
        mounts: Vec::new(),
        deadline: secs(1),
    });
    let second = async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        s.sandbox
            .run(Job {
                argv: vec!["python".into(), "-c".into(), "1".into()],
                env: Vec::new(),
                mounts: Vec::new(),
                deadline: secs(1),
            })
            .await
    };
    let (first, second) = tokio::join!(long, second);
    assert!(first.unwrap().timed_out);
    let e = second.unwrap_err();
    assert_eq!(e, SandboxError::Busy);
    assert_eq!(e.to_string(), BUSY_MESSAGE);
    assert_eq!(BUSY_MESSAGE, "The server is busy — try again in a moment");
}

#[tokio::test]
async fn missing_runtime_fails_loudly() {
    let _g = SERIAL.lock().await;
    let empty = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let e = Sandbox::new(dev_cfg(empty.path(), scratch.path()))
        .err()
        .expect("an empty runtime folder is refused");
    assert!(
        e.to_string().contains("scripts/build-python-wasi.sh"),
        "{e:#}"
    );

    // A runtime without its standard library is refused too.
    std::fs::write(empty.path().join("python.wasm"), b"\0asm").unwrap();
    let e = Sandbox::new(dev_cfg(empty.path(), scratch.path()))
        .err()
        .expect("a runtime with no stdlib is refused");
    assert!(
        format!("{e:#}").contains("scripts/build-python-wasi.sh"),
        "{e:#}"
    );

    // So is a missing scratch folder.
    let e = Sandbox::new(dev_cfg(runtime_dir(), scratch.path().join("nope")))
        .err()
        .expect("a missing scratch folder is refused");
    let e = e.to_string();
    assert!(
        e.contains("nope is missing") && e.contains("mount its own tmpfs"),
        "{e}"
    );
}

#[tokio::test]
async fn stdlib_loads_from_pyc() {
    let _g = SERIAL.lock().await;
    // Both runtime scripts precompile the standard library; a stale
    // or mismatched .pyc would be ignored silently and start-up would be
    // several times slower (Task 1).
    let o = run(Job {
        argv: vec![
            "python".into(),
            "-v".into(),
            "-c".into(),
            "import json".into(),
        ],
        env: Vec::new(),
        mounts: Vec::new(),
        deadline: secs(10),
    })
    .await;
    assert_eq!(o.exit_code, Some(0), "{o:?}");
    let pyc = "# code object from '/lib/python3.15/json/__pycache__/__init__.cpython-315.pyc'";
    assert!(o.stderr.contains(pyc), "{}", o.stderr);
}

#[cfg(unix)]
fn set_mode(p: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// No Unix permission bits on Windows: the fixture's folder stays writable.
#[cfg(not(unix))]
fn set_mode(_p: &Path, _mode: u32) {}

fn spin(deadline: Duration) -> Job {
    Job {
        argv: vec!["python".into(), "-c".into(), "while True: pass".into()],
        env: Vec::new(),
        mounts: Vec::new(),
        deadline,
    }
}

// Review round 1, C1: a guest can't use up the host's file descriptors.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn handle_flood_is_capped() {
    let _g = SERIAL.lock().await;
    let sb = shared().sandbox.clone();
    // Holds every handle it can get, reporting as it goes, then waits.
    let code = r#"
import os, time
fds = []
for i in range(10000):
    fds.append(os.open('/tmp/f%d' % (i % 4), os.O_CREAT | os.O_RDONLY))
    if i % 10 == 0:
        print(len(fds), flush=True)
time.sleep(3)
"#;
    let flood = tokio::spawn({
        let sb = sb.clone();
        let code = code.to_string();
        async move {
            sb.run(Job {
                argv: vec!["python".into(), "/work/main.py".into()],
                env: Vec::new(),
                mounts: vec![work(&[("main.py", &code)])],
                deadline: secs(4),
            })
            .await
        }
    });
    tokio::time::sleep(Duration::from_millis(1000)).await;
    // During and after the flood the host still works…
    let host_file = std::fs::File::open(env!("CARGO_MANIFEST_DIR").to_string() + "/Cargo.toml");
    assert!(host_file.is_ok(), "{host_file:?}");
    let listener = std::net::TcpListener::bind("127.0.0.1:0");
    assert!(listener.is_ok(), "{listener:?}");
    // …and so does another learner's run (the scratch folder may not be
    // empty yet, so this doesn't use `py`).
    let other = sb
        .run(Job {
            argv: vec!["python".into(), "-c".into(), "print('other')".into()],
            env: Vec::new(),
            mounts: vec![work(&[("a.txt", "a")])],
            deadline: secs(10),
        })
        .await
        .unwrap();
    assert_eq!(other.stdout, "other\n", "{other:?}");
    let o = flood.await.unwrap().unwrap();
    let held: usize = o
        .stdout
        .lines()
        .last()
        .and_then(|w| w.parse().ok())
        .unwrap_or_else(|| panic!("{o:?}"));
    assert!(held < MAX_HANDLES, "the guest held {held} handles");
    assert!(o.exit_code.is_none() && !o.timed_out, "{o:?}");
    assert!(o.stderr.contains(TOO_MANY_FILES), "{o:?}");
    assert_scratch_empty(shared().scratch.path());
}

// Review round 1, I1: a spinning guest yields, so the executor keeps going.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn spinning_guests_do_not_stall_the_executor() {
    let _g = SERIAL.lock().await;
    let sb = shared().sandbox.clone();
    let spinners: Vec<_> = (0..4)
        .map(|_| {
            let sb = sb.clone();
            tokio::spawn(async move { sb.run(spin(secs(3))).await })
        })
        .collect();
    let beat = tokio::spawn(async {
        let mut worst = Duration::ZERO;
        let start = Instant::now();
        let mut last = Instant::now();
        while start.elapsed() < Duration::from_millis(2500) {
            tokio::time::sleep(Duration::from_millis(20)).await;
            let now = Instant::now();
            worst = worst.max(now - last);
            last = now;
        }
        worst
    });
    let worst = beat.await.unwrap();
    for s in spinners {
        assert!(s.await.unwrap().unwrap().timed_out);
    }
    assert!(
        worst < Duration::from_millis(300),
        "a 20 ms heartbeat stalled {worst:?}"
    );
    assert_scratch_empty(shared().scratch.path());
}

// Review round 1, I2: the CPU deadline is wall time, not a count of ticks.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ten_second_deadline_ends_on_time() {
    let _g = SERIAL.lock().await;
    let sb = shared().sandbox.clone();
    let t = Instant::now();
    let o = sb.run(spin(secs(10))).await.unwrap();
    let took = t.elapsed();
    assert!(o.timed_out, "{o:?}");
    assert!(
        took >= secs(10) && took < Duration::from_millis(10_500),
        "took {took:?}"
    );
    assert_scratch_empty(shared().scratch.path());
}

// Review round 1, I1: dropping the run stops a spinning guest at once.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn outer_cancel_stops_a_spinning_guest() {
    let _g = SERIAL.lock().await;
    let sb = shared().sandbox.clone();
    let t = Instant::now();
    let r = tokio::time::timeout(Duration::from_millis(300), sb.run(spin(secs(10)))).await;
    let took = t.elapsed();
    assert!(r.is_err(), "the outer timeout fired");
    assert!(took < Duration::from_millis(500), "cancel took {took:?}");
    assert_scratch_empty(shared().scratch.path());
    let o = py("print('next')", &[], secs(10)).await;
    assert_eq!(o.stdout, "next\n");
}

// Review round 1, I3: a run may not write more than its scratch budget.
#[tokio::test]
async fn scratch_writes_over_budget_fail() {
    let _g = SERIAL.lock().await;
    let cases = [
        // Writes 32 MiB and exits at once, before any periodic check.
        "open('/tmp/big', 'wb').write(b'x' * (32 << 20))",
        // Keeps writing to /tmp until it's stopped.
        "f = open('/tmp/big', 'wb')\nwhile True: f.write(b'x' * (1 << 20)); f.flush()",
        // Many small files in /work.
        "i = 0\nwhile True:\n    open('/work/f%d' % i, 'wb').write(b'x' * 65536); i += 1",
    ];
    for code in cases {
        let t = Instant::now();
        let o = py(code, &[], secs(10)).await;
        assert!(
            o.exit_code.is_none() && !o.timed_out && o.stderr.contains(WROTE_TOO_MUCH),
            "{code}: {o:?}"
        );
        assert!(t.elapsed() < secs(5), "{code} took {:?}", t.elapsed());
    }
    // Under the budget is fine.
    let o = py(
        "open('/tmp/ok', 'wb').write(b'x' * (8 << 20))",
        &[],
        secs(10),
    )
    .await;
    assert_eq!(o.exit_code, Some(0), "{o:?}");
}

// Review round 1, I3: the scratch folder must be a tmpfs big enough for every
// slot's budget, unless the dev flag says otherwise.
#[tokio::test]
async fn scratch_must_be_a_sized_tmpfs() {
    let _g = SERIAL.lock().await;
    let scratch = tempfile::tempdir().unwrap();
    let e = Sandbox::new(SandboxConfig::new(runtime_dir(), scratch.path()))
        .err()
        .expect("an ordinary folder is refused");
    let msg = format!("{e:#}");
    assert!(
        msg.contains("tmpfs") && msg.contains("--sandbox-dev-scratch"),
        "{msg}"
    );
}

// Review round 1, M1: exit codes of 126 and above are the program's own.
#[tokio::test]
async fn high_exit_codes_are_reported() {
    let _g = SERIAL.lock().await;
    for (code, want) in [
        (125, 125),
        (126, 126),
        (127, 127),
        (130, 130),
        (255, 255),
        (256, 0),
        (1000, 232),
    ] {
        let o = py(&format!("import sys; sys.exit({code})"), &[], secs(10)).await;
        assert_eq!(o.exit_code, Some(want), "sys.exit({code}): {o:?}");
        assert!(!o.stderr.contains(TRAP_MESSAGE), "{o:?}");
    }
}

// Review rounds 1 and 2, M5: everything the guest has written survives a
// timeout. stdout is block-buffered, as natively into a pipe, so a print
// that is still in Python's own buffer is lost with the guest, as it is when
// the local app kills `python3` at its timeout.
#[tokio::test]
async fn written_output_survives_a_timeout() {
    let _g = SERIAL.lock().await;
    let o = py(
        "print('before', flush=True)\nwhile True: pass",
        &[],
        secs(1),
    )
    .await;
    assert!(o.timed_out, "{o:?}");
    assert_eq!(o.stdout, "before\n");
    // 400,000 bytes printed without a flush: all but what is still in
    // Python's buffer arrive (io.DEFAULT_BUFFER_SIZE, 128 KiB in 3.15, the
    // same natively).
    let o = py(
        "import io, sys\nprint(io.DEFAULT_BUFFER_SIZE, file=sys.stderr)\n\
         for i in range(40000): print('%9d' % i)\nwhile True: pass",
        &[],
        secs(1),
    )
    .await;
    assert!(o.timed_out, "{o:?}");
    let buffer: usize = o.stderr.trim().parse().expect(&o.stderr);
    assert!(
        o.stdout.len() >= 400_000 - buffer,
        "kept {} bytes with a {buffer}-byte buffer",
        o.stdout.len()
    );
    assert!(o.stdout.starts_with("        0\n        1\n"));
    // Output from stderr, which Python never buffers, is all there.
    let o = py(
        "import sys\nfor i in range(1000): print(i, file=sys.stderr)\nwhile True: pass",
        &[],
        secs(1),
    )
    .await;
    assert!(o.stderr.ends_with("999\n"), "{o:?}");
}

// Review round 2, I3 (a): a file that is open but unlinked still counts.
// Unix only: the count reads the process's open files (/proc/self/fd,
// /dev/fd); Windows has no such list there, and `unlinked_open_bytes` is 0
// (a gap on Windows, reported in ci-fix-2-report.md).
#[cfg(unix)]
#[tokio::test]
async fn unlinked_open_files_count_against_the_budget() {
    let _g = SERIAL.lock().await;
    let code = r#"
import os
f = open('/tmp/hidden', 'wb')
os.unlink('/tmp/hidden')
chunk = b'x' * (1 << 20)
for _ in range(1024):
    f.write(chunk)
    f.flush()
print('wrote 1 GiB')
"#;
    let o = py(code, &[], secs(10)).await;
    assert!(
        o.exit_code.is_none() && o.stderr.contains(WROTE_TOO_MUCH),
        "{o:?}"
    );
    assert!(!o.stdout.contains("wrote 1 GiB"), "{o:?}");
}

// Review round 2, I3 (b): paths past PATH_MAX, and depth by dir_fd, still
// count.
#[tokio::test]
async fn deep_paths_count_against_the_budget() {
    let _g = SERIAL.lock().await;
    let long_path = r#"
import os
p = '/tmp'
while len(p) < 1009:
    p += '/' + 'd' * 50
    os.mkdir(p)
fd = os.open('/tmp', os.O_RDONLY)
for part in p[len('/tmp/'):].split('/'):
    nfd = os.open(part, os.O_RDONLY, dir_fd=fd)
    os.close(fd)
    fd = nfd
out = os.open('big', os.O_CREAT | os.O_WRONLY, dir_fd=fd)
chunk = b'x' * (1 << 20)
for _ in range(512):
    os.write(out, chunk)
print('wrote 512 MiB')
"#;
    let deep = r#"
import os
fd = os.open('/tmp', os.O_RDONLY)
for i in range(5020):
    os.mkdir('d', dir_fd=fd)
    nfd = os.open('d', os.O_RDONLY, dir_fd=fd)
    os.close(fd)
    fd = nfd
out = os.open('big', os.O_CREAT | os.O_WRONLY, dir_fd=fd)
chunk = b'x' * (1 << 20)
for _ in range(512):
    os.write(out, chunk)
print('wrote 512 MiB')
"#;
    // In a dev run the walk is the only limit and it runs every 100 ms, so a
    // fast writer can finish its 512 MiB, and print its line, between two
    // walks. The outcome doesn't depend on that race: the measurement at the
    // end of the run still finds the files and stops it as over budget, with
    // no exit code, whatever the guest printed. (On the server each slot's
    // own tmpfs stops the writes themselves.)
    for code in [long_path, deep] {
        let o = py(code, &[], secs(15)).await;
        assert_eq!(o.exit_code, None, "{o:?}");
        assert!(!o.timed_out, "stopped by the budget, not the clock: {o:?}");
        assert!(o.stderr.contains(WROTE_TOO_MUCH), "{o:?}");
    }
}

// Review round 2: printing runs at block-buffered speed, and output written
// before a timeout is still kept (`written_output_survives_a_timeout`).
//
// Judged against a baseline measured in the same run, so a loaded machine
// (the gates run builds and suites side by side) slows both alike: the same
// 300k prints into an in-memory `StringIO`, which never touches the
// sandbox's output. Printing to stdout must take under twice that. Measured
// on an idle M-series Mac (2026-10-21): stdout 0.43 s, the baseline 0.57 s;
// a write per line (`print(i, flush=True)`, what unbuffered or line-buffered
// output costs) 1.9 s, over three times the baseline. Each is the best of
// three runs, taken in turn, so one stall doesn't decide it.
#[tokio::test]
async fn printing_is_fast() {
    let _g = SERIAL.lock().await;
    shared(); // compiled before the clock starts
    const PRINT: &str = "for i in range(300000): print(i)";
    const BASELINE: &str = "import io\nb = io.StringIO()\nfor i in range(300000): print(i, file=b)";
    let (mut printing, mut baseline) = (Duration::MAX, Duration::MAX);
    for _ in 0..3 {
        let t = Instant::now();
        let o = py(BASELINE, &[], secs(60)).await;
        baseline = baseline.min(t.elapsed());
        assert_eq!(o.exit_code, Some(0), "{o:?}");
        let t = Instant::now();
        let o = py(PRINT, &[], secs(60)).await;
        printing = printing.min(t.elapsed());
        assert_eq!(o.exit_code, Some(0), "{o:?}");
        assert!(!o.timed_out, "{o:?}");
        assert!(o.stdout.ends_with("299999\n") || o.truncated, "{o:?}");
    }
    println!("300k lines took {printing:?}; the same into a StringIO {baseline:?}");
    assert!(
        printing < baseline * 2,
        "300k lines took {printing:?}, against {baseline:?} into a StringIO: printing isn't block-buffered"
    );
}

// Review round 2, I3: each run uses only its own slot's scratch folder.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_run_uses_its_own_slot_folder() {
    let _g = SERIAL.lock().await;
    let s = shared();
    let slots: Vec<PathBuf> = (0..s.sandbox.config().slots)
        .map(|k| s.scratch.path().join(k.to_string()))
        .collect();
    assert!(slots.iter().all(|d| d.is_dir()), "slot folders made");
    let sleeper = |sb: Arc<Sandbox>| {
        tokio::spawn(async move {
            sb.run(Job {
                argv: vec![
                    "python".into(),
                    "-c".into(),
                    "import time; time.sleep(1.5)".into(),
                ],
                env: Vec::new(),
                mounts: Vec::new(),
                deadline: secs(5),
            })
            .await
        })
    };
    let a = sleeper(s.sandbox.clone());
    let b = sleeper(s.sandbox.clone());
    tokio::time::sleep(Duration::from_millis(700)).await;
    let busy: Vec<usize> = slots
        .iter()
        .map(|d| std::fs::read_dir(d).unwrap().count())
        .collect();
    assert_eq!(busy.iter().sum::<usize>(), 2, "{busy:?}");
    assert!(
        busy.iter().all(|&n| n <= 1),
        "two runs shared a slot: {busy:?}"
    );
    a.await.unwrap().unwrap();
    b.await.unwrap().unwrap();
    assert_scratch_empty(s.scratch.path());
}
