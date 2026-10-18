//! Plan 2c Task 2: what a guest can and can't reach inside the sandbox.
//!
//! These need the Python runtime. It is found at `$TRAINER_PYTHON_WASI`, or
//! else at `third_party/python-wasi/runtime/`; when it is missing every test
//! fails with the instruction to run `scripts/fetch-python-wasi.sh`. The
//! tests run one at a time (they share one sandbox, and two measure memory
//! and the scratch folder), and each checks the scratch folder is empty after
//! its runs.
#![cfg(feature = "sandbox")]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use trainer::check::command::ProcessOutput;
use trainer::sandbox::{
    Job, Mount, Sandbox, SandboxConfig, SandboxError, BUSY_MESSAGE, MODULE, OUTPUT_CAP,
    TRAP_MESSAGE, WORK,
};

static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn runtime_dir() -> PathBuf {
    let dir = std::env::var_os("TRAINER_PYTHON_WASI")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("third_party/python-wasi/runtime")
        });
    assert!(
        dir.join("python.wasm").is_file(),
        "the Python sandbox runtime is missing at {}: run scripts/fetch-python-wasi.sh \
         (or set TRAINER_PYTHON_WASI to a runtime folder)",
        dir.display()
    );
    dir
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
        let sandbox = Sandbox::new(SandboxConfig::new(runtime_dir(), scratch.path())).unwrap();
        Shared { sandbox, scratch }
    })
}

fn assert_scratch_empty(dir: &Path) {
    let left: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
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

/// The process's resident memory now, in bytes.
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
        let leftover = scratch.path().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir_all(leftover.join("work/deep")).unwrap();
        std::fs::write(leftover.join("work/deep/f.py"), "x").unwrap();
        std::fs::write(scratch.path().join("keep.txt"), "not ours").unwrap();
        let mut cfg = SandboxConfig::new(runtime_dir(), scratch.path());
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
    assert!(!s.leftover.exists(), "the leftover run folder was swept");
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
    let left: Vec<_> = std::fs::read_dir(s.scratch.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(left, vec![std::ffi::OsString::from("keep.txt")]);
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
    let e = Sandbox::new(SandboxConfig::new(empty.path(), scratch.path()))
        .err()
        .expect("an empty runtime folder is refused");
    assert!(
        e.to_string().contains("scripts/fetch-python-wasi.sh"),
        "{e:#}"
    );

    // A runtime without its standard library is refused too.
    std::fs::write(empty.path().join("python.wasm"), b"\0asm").unwrap();
    let e = Sandbox::new(SandboxConfig::new(empty.path(), scratch.path()))
        .err()
        .expect("a runtime with no stdlib is refused");
    assert!(
        format!("{e:#}").contains("scripts/fetch-python-wasi.sh"),
        "{e:#}"
    );

    // So is a missing scratch folder.
    let e = Sandbox::new(SandboxConfig::new(
        runtime_dir(),
        scratch.path().join("nope"),
    ))
    .err()
    .expect("a missing scratch folder is refused");
    assert!(e.to_string().contains("mount a tmpfs there"), "{e:#}");
}

#[tokio::test]
async fn stdlib_loads_from_pyc() {
    let _g = SERIAL.lock().await;
    // scripts/fetch-python-wasi.sh precompiles the standard library; a stale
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
