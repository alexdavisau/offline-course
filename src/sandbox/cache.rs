//! The compiled `python.wasm` kept between starts (Plan 10): compiling it
//! takes about 30 s, which the local app would otherwise pay at every
//! start. One cache file per runtime and engine, named by the runtime's
//! SHA-256 and the engine's compatibility hash (which covers the wasmtime
//! version and the compiler settings), beside a file holding the cache
//! file's own SHA-256. A cache file is used only when its bytes match that
//! digest; on any mismatch or error the module is compiled again and the
//! cache rewritten. Only wasmtime's own `serialize` output is ever written
//! there.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use anyhow::Context as _;
use sha2::{Digest, Sha256};
use wasmtime::{Engine, Module};

use super::runtime::hex;
use super::FETCH_HINT;

/// The two files of one cache entry.
struct Entry {
    module: PathBuf,
    digest: PathBuf,
}

fn entry(dir: &Path, engine: &Engine, wasm: &[u8]) -> Entry {
    let mut h = DefaultHasher::new();
    engine.precompile_compatibility_hash().hash(&mut h);
    let wasm_sha = hex(&Sha256::digest(wasm));
    let name = format!("python-{}-{:016x}", &wasm_sha[..16], h.finish());
    Entry {
        module: dir.join(format!("{name}.cwasm")),
        digest: dir.join(format!("{name}.sha256")),
    }
}

/// `wasm` compiled by `engine`, from the cache in `dir` when it holds this
/// runtime's module for this engine, intact. The flag says whether it came
/// from the cache. Failing to write the cache only costs the next start.
pub(super) fn load(engine: &Engine, wasm: &Path, dir: &Path) -> anyhow::Result<(Module, bool)> {
    let bytes = std::fs::read(wasm)
        .with_context(|| format!("could not read {} ({FETCH_HINT})", wasm.display()))?;
    let e = entry(dir, engine, &bytes);
    if let Some(module) = cached(engine, &e) {
        return Ok((module, true));
    }
    let module = Module::new(engine, &bytes)
        .with_context(|| format!("could not compile {} ({FETCH_HINT})", wasm.display()))?;
    if let Err(err) = store(&module, dir, &e) {
        eprintln!("note: could not keep the compiled Python for next time: {err:#}");
    }
    Ok((module, false))
}

fn cached(engine: &Engine, e: &Entry) -> Option<Module> {
    let want = std::fs::read_to_string(&e.digest).ok()?;
    let bytes = std::fs::read(&e.module).ok()?;
    if hex(&Sha256::digest(&bytes)) != want.trim() {
        return None;
    }
    // SAFETY: these bytes match the digest recorded when `store` wrote
    // them, so they are `Module::serialize` output from this engine's
    // configuration (the file name carries its compatibility hash);
    // wasmtime refuses, with an error, output of another version.
    // Deserialised from memory, so the file can't change underneath it.
    unsafe { Module::deserialize(engine, &bytes) }.ok()
}

/// Writes `module` and its digest, each through a temporary file renamed
/// into place, then removes other entries (older runtimes or engines).
fn store(module: &Module, dir: &Path, e: &Entry) -> anyhow::Result<()> {
    crate::platform::dir_builder(0o700)
        .recursive(true)
        .create(dir)
        .with_context(|| format!("could not make {}", dir.display()))?;
    let bytes = module.serialize()?;
    let digest = hex(&Sha256::digest(&bytes));
    write_atomic(dir, &e.module, &bytes)?;
    write_atomic(dir, &e.digest, digest.as_bytes())?;
    remove_stale(dir, &[&e.module, &e.digest]);
    Ok(())
}

/// Removes the cache entries in `dir` other than `keep`: only finished
/// `python-*.cwasm` and `python-*.sha256` files, never another writer's
/// temporary file still being written.
fn remove_stale(dir: &Path, keep: &[&Path]) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for old in entries.flatten() {
        let path = old.path();
        let name = old.file_name().to_string_lossy().into_owned();
        let entry =
            name.starts_with("python-") && (name.ends_with(".cwasm") || name.ends_with(".sha256"));
        if entry && !keep.contains(&path.as_path()) {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// Writes `bytes` to `path` through a temporary file of its own in `dir`,
/// renamed into place, so writers never share a temporary file.
///
/// On Windows a rename onto a file that another writer is replacing at that
/// moment, or that a reader has open, fails with "Access is denied" (two
/// app windows compiling at once, ci-measure-3). That is transient, so the
/// rename is tried again for about a second before giving up.
fn write_atomic(dir: &Path, path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    use std::io::Write as _;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)
        .with_context(|| format!("could not write in {}", dir.display()))?;
    tmp.write_all(bytes)
        .with_context(|| format!("could not write {}", tmp.path().display()))?;
    let mut tries = 0u64;
    loop {
        match tmp.persist(path) {
            Ok(_) => return Ok(()),
            Err(e)
                if cfg!(windows)
                    && e.error.kind() == std::io::ErrorKind::PermissionDenied
                    && tries < 20 =>
            {
                tries += 1;
                tmp = e.file;
                std::thread::sleep(std::time::Duration::from_millis(5 * tries));
            }
            Err(e) => {
                return Err(e.error).with_context(|| format!("could not write {}", path.display()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_keeps_temporary_files_and_the_current_entry() {
        let d = tempfile::tempdir().unwrap();
        let p = |n: &str| d.path().join(n);
        for n in [
            "python-new.cwasm",
            "python-new.sha256",
            "python-old.cwasm",
            "python-old.sha256",
            "python-new.cwasm.tmp",
            ".tmpAbC123",
            "notes.txt",
        ] {
            std::fs::write(p(n), b"x").unwrap();
        }
        remove_stale(d.path(), &[&p("python-new.cwasm"), &p("python-new.sha256")]);
        let mut left: Vec<String> = std::fs::read_dir(d.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(
            left,
            [
                ".tmpAbC123",
                "notes.txt",
                "python-new.cwasm",
                "python-new.cwasm.tmp",
                "python-new.sha256"
            ]
        );
    }

    #[test]
    fn writes_go_through_their_own_temporary_files() {
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("python-x.cwasm");
        let writers: Vec<_> = (0..8u8)
            .map(|i| {
                let (dir, target) = (d.path().to_path_buf(), target.clone());
                std::thread::spawn(move || write_atomic(&dir, &target, &[i; 4096]).unwrap())
            })
            .collect();
        for w in writers {
            w.join().unwrap();
        }
        let bytes = std::fs::read(&target).unwrap();
        assert_eq!(bytes.len(), 4096);
        assert!(bytes.iter().all(|b| *b == bytes[0]), "a torn write");
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 1);
    }
}
