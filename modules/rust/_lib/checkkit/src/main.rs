//! The launcher: builds a lesson's `check.rs` against the checkkit library
//! and runs it. Every Rust lesson's check is
//!
//! ```text
//! cargo run --offline -q --config build.target-dir="../.rust-target"
//!     --manifest-path $MODULE_DIR/_lib/checkkit/Cargo.toml -- $LESSON_DIR [goal]
//! ```
//!
//! run in the learner's working copy, so the shared target folder is
//! `<work>/../.rust-target`: in the app, one folder per learner and course,
//! next to the working copies and never inside one. The check crate is made
//! at `<target>/trainer/checks/<lesson>/` from the lesson's `check.rs`, built
//! there, and run with the goal as its first argument. Its stdout (the fail
//! lines) and exit code are passed on as they are.

use std::path::{Path, PathBuf};
use std::process::Command;

use std::time::Duration;

use checkkit::{
    cargo, fail, target_root, toml_path, write_if_changed, LessonLock, LOCK_STALE_SECS,
    LOCK_WAIT_SECS, PROFILE,
};

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(lesson_dir) = args.next().map(PathBuf::from) else {
        fail("the lesson's check was started without its lesson folder");
        return;
    };
    let rest: Vec<String> = args.collect();
    let check_rs = match std::fs::read_to_string(lesson_dir.join("check.rs")) {
        Ok(s) => s,
        Err(e) => {
            fail(&format!("the lesson's check.rs couldn't be read: {e}"));
            return;
        }
    };
    let name = |p: Option<&Path>| {
        p.and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let id: String = format!("{}-{}", name(lesson_dir.parent()), name(Some(&lesson_dir)))
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let pkg = format!("check-{id}");
    let root = target_root();
    let dir = root.join("trainer").join("checks").join(&pkg);
    // Two Checks of one lesson at once would share its scratch crates and
    // programs, so the second waits for the first.
    let lock = match LessonLock::take(
        &root
            .join("trainer")
            .join("locks")
            .join(format!("{pkg}.lock")),
        Duration::from_secs(LOCK_WAIT_SECS),
        Duration::from_secs(LOCK_STALE_SECS),
    ) {
        Ok(l) => l,
        Err(msg) => {
            fail(&msg);
            return;
        }
    };
    let module = std::env::var("MODULE_DIR")
        .map(PathBuf::from)
        .unwrap_or_default();
    let manifest = format!(
        "[package]\nname = \"{pkg}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n\n[dependencies]\ncheckkit = {{ path = {} }}\n\n{PROFILE}",
        toml_path(&module.join("_lib").join("checkkit"))
    );
    if let Err(e) = write_if_changed(&dir.join("Cargo.toml"), &manifest)
        .and_then(|_| write_if_changed(&dir.join("src").join("main.rs"), &check_rs))
    {
        fail(&format!(
            "the check couldn't set up its scratch folder: {e}"
        ));
        return;
    }
    // `return` drops the lock; `exit` below would skip that, so it is
    // dropped by hand first.
    let status = Command::new(cargo())
        .args(["run", "--offline", "-q", "--manifest-path"])
        .arg(dir.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(&root)
        .arg("--")
        .args(&rest)
        .status();
    drop(lock);
    match status {
        Ok(s) => std::process::exit(s.code().unwrap_or(1)),
        Err(e) => fail(&format!(
            "couldn't start cargo to run the lesson's check: {e}"
        )),
    }
}
