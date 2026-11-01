//! R5 (Plan 2f): a `command` check ends its whole process group, so a
//! check's background jobs, its reader threads and its pipe fds are all gone
//! once it finishes. One test only, so the thread and fd counts of this
//! binary aren't shared with tests running in parallel.
#![cfg(all(feature = "local", unix))]

use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};
use trainer::check::{run_check, CheckContext, CheckSpec};

fn ctx(dir: &Path) -> CheckContext<'_> {
    CheckContext {
        module_dir: dir,
        lesson_dir: dir,
        work_dir: dir,
        answer: None,
        answers: None,
        nvim_lesson: false,
        exec: trainer::check::exec::default_exec(),
    }
}

fn sh(script: &str) -> CheckSpec {
    CheckSpec::Command {
        run: vec!["/bin/sh".into(), "-c".into(), script.into()],
        timeout_secs: 1,
        env: Default::default(),
    }
}

/// This process's threads: `/proc/self/task` on Linux, `ps -M` (a header
/// plus one line per thread) on macOS.
fn threads() -> usize {
    if let Ok(dir) = std::fs::read_dir("/proc/self/task") {
        return dir.count();
    }
    let o = Command::new("ps")
        .args(["-M", "-p", &std::process::id().to_string()])
        .output()
        .unwrap();
    String::from_utf8_lossy(&o.stdout).lines().count() - 1
}

/// This process's open fds (the listing's own fd is counted every time).
fn fds() -> usize {
    std::fs::read_dir("/dev/fd").unwrap().count()
}

/// Processes whose command line contains `sleep <tag>`. pgrep is run
/// directly, not through a shell, so no ancestor's command line matches.
fn survivors(tag: &str) -> usize {
    let o = Command::new("pgrep")
        .args(["-f", &format!("sleep {tag}")])
        .output()
        .unwrap();
    String::from_utf8_lossy(&o.stdout).lines().count()
}

/// Ends anything this test left behind, even when an assertion fails.
struct Cleanup;
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = Command::new("pkill")
            .args(["-f", "sleep 71[01][0-9]"])
            .status();
    }
}

#[test]
fn descendants_threads_and_fds_are_released() {
    let _cleanup = Cleanup;
    let d = tempfile::tempdir().unwrap();
    let timeout = "the check took longer than 1 s — is there an infinite loop?";
    // (tags that must not survive, script, expected failures)
    let cases: [(&[&str], &str, &[&str]); 3] = [
        (&["7101", "7111"], "sleep 7101 & sleep 7111", &[timeout]),
        (&["7102"], "sleep 7102 & exit 0", &[]),
        (
            &["7103"],
            "sleep 7103 >/dev/null 2>&1 </dev/null & exit 0",
            &[],
        ),
    ];
    let (base_threads, base_fds) = (threads(), fds());
    println!("R5 baseline: threads={base_threads} fds={base_fds}");
    for (tags, script, expected) in cases {
        let start = Instant::now();
        for _ in 0..20 {
            let o = run_check(&sh(script), &ctx(d.path()));
            assert_eq!(o.failures, expected, "{script}");
            assert_eq!(o.passed, expected.is_empty(), "{script}");
        }
        let took = start.elapsed();
        // SIGKILL is delivered asynchronously: give the kernel up to 1 s to
        // remove the processes before counting what survived.
        let settle = Instant::now() + Duration::from_secs(1);
        while tags.iter().any(|t| survivors(t) > 0) && Instant::now() < settle {
            std::thread::sleep(Duration::from_millis(50));
        }
        let left: Vec<(&str, usize)> = tags.iter().map(|t| (*t, survivors(t))).collect();
        let (t, f) = (threads(), fds());
        println!("R5 {script:?} x20 in {took:?}: survivors={left:?} threads={t} fds={f}");
        for (tag, n) in &left {
            assert_eq!(*n, 0, "{n} `sleep {tag}` survived {script:?}");
        }
        assert!(
            t <= base_threads + 1,
            "threads {t}, baseline {base_threads}"
        );
        assert!(f <= base_fds + 1, "fds {f}, baseline {base_fds}");
        assert!(
            took < Duration::from_millis(20 * 1600),
            "{script:?} took {took:?}"
        );
    }
}
