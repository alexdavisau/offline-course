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
    write_atomic(&e.module, &bytes)?;
    write_atomic(&e.digest, digest.as_bytes())?;
    for old in std::fs::read_dir(dir)?.flatten() {
        let path = old.path();
        let name = old.file_name();
        let ours = path == e.module || path == e.digest;
        if !ours && name.to_string_lossy().starts_with("python-") {
            let _ = std::fs::remove_file(path);
        }
    }
    Ok(())
}

fn write_atomic(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes).with_context(|| format!("could not write {}", tmp.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("could not write {}", path.display()))?;
    Ok(())
}
