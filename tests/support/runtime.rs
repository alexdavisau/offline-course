//! The Python sandbox runtime the sandbox tests run on, shared by
//! `tests/sandbox_checks.rs` and `tests/sandbox_escape.rs`.
//!
//! The rule: the runtime is found at `$TRAINER_PYTHON_WASI`, else at
//! `third_party/python-wasi/runtime/`, and its `python.wasm` must match a
//! SHA-256 that `VERSIONS.txt` records. Our own build (`build_wasm_sha256`)
//! is always accepted. The interim test build (`interim_wasm_sha256`, no
//! `_sqlite3`) is accepted only with `TRAINER_SANDBOX_INTERIM=1`, and then
//! every test that needs `_sqlite3` fails, naming it ([`require_sqlite`]).
//! A missing or unrecorded runtime fails every test, saying how to build
//! ours.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use sha2::{Digest, Sha256};

/// The environment variable that accepts the interim test runtime.
pub const INTERIM_OPT_IN: &str = "TRAINER_SANDBOX_INTERIM";

/// How to get our runtime, as one command.
pub const BUILD_OURS: &str = "run scripts/build-python-wasi-ci.sh (needs Docker) to build and install ours, or set TRAINER_PYTHON_WASI to a runtime you have";

/// The recorded runtimes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Runtime {
    /// Our own build, with `_sqlite3`.
    Ours,
    /// The interim test build, without `_sqlite3`, accepted by opt-in only.
    Interim,
}

/// The harness rule for the runtime in `dir`, given the text of
/// `VERSIONS.txt` and whether `TRAINER_SANDBOX_INTERIM=1` is set.
pub fn check_runtime(dir: &Path, versions: &str, interim_ok: bool) -> Result<Runtime, String> {
    let wasm = dir.join("python.wasm");
    let bytes = std::fs::read(&wasm).map_err(|_| {
        format!(
            "the Python sandbox runtime is missing: there is no {} ({BUILD_OURS}, or set \
             TRAINER_PYTHON_WASI to a runtime folder)",
            wasm.display()
        )
    })?;
    let recorded = |key: &str| {
        versions
            .lines()
            .find_map(|l| l.strip_prefix(key))
            .map(|v| v.trim().to_string())
            .ok_or_else(|| format!("VERSIONS.txt records no {key}"))
    };
    let got: String = Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if got == recorded("build_wasm_sha256:")? {
        Ok(Runtime::Ours)
    } else if got == recorded("interim_wasm_sha256:")? {
        if interim_ok {
            Ok(Runtime::Interim)
        } else {
            Err(format!(
                "{} is the interim test runtime, which the tests accept only with \
                 {INTERIM_OPT_IN}=1 ({BUILD_OURS})",
                wasm.display()
            ))
        }
    } else {
        Err(format!(
            "{} (SHA-256 {got}) is not a runtime VERSIONS.txt records ({BUILD_OURS})",
            wasm.display()
        ))
    }
}

/// Where the runtime is looked for.
fn located() -> PathBuf {
    std::env::var_os("TRAINER_PYTHON_WASI")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("third_party/python-wasi/runtime")
        })
}

/// The accepted runtime, checked once per test binary; any refusal panics.
pub fn runtime() -> Runtime {
    static CHECKED: OnceLock<Result<Runtime, String>> = OnceLock::new();
    let r = CHECKED.get_or_init(|| {
        let versions = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("third_party/python-wasi/VERSIONS.txt"),
        )
        .map_err(|e| format!("VERSIONS.txt can't be read: {e}"))?;
        let interim_ok = std::env::var(INTERIM_OPT_IN).is_ok_and(|v| v == "1");
        check_runtime(&located(), &versions, interim_ok)
    });
    match r {
        Ok(rt) => *rt,
        Err(e) => panic!("{e}"),
    }
}

/// The runtime folder, once [`runtime`] has accepted it.
pub fn runtime_dir() -> PathBuf {
    runtime();
    located()
}

/// Fails `test` unless the runtime has `_sqlite3` (our own build).
pub fn require_sqlite(test: &str) {
    if runtime() == Runtime::Interim {
        panic!(
            "{test} needs _sqlite3, which the interim test runtime ({INTERIM_OPT_IN}=1) \
             doesn't have: {BUILD_OURS}"
        );
    }
}
