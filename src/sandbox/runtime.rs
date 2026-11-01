//! Is the runtime the one we built? `serve` checks the Python runtime it is
//! given against what `third_party/python-wasi/VERSIONS.txt` records for our
//! own build, baked into the binary when it is compiled:
//! - `build_wasm_sha256`, the SHA-256 of `python.wasm`;
//! - `build_stdlib_sha256`, a digest of the standard library: the SHA-256 of
//!   its manifest, one `sha256sum` line (`<hex>  ./<path>`) per regular file
//!   under `lib/`, sorted by path bytes. The same digest in a shell, from
//!   inside `lib/`:
//!   `find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum | sha256sum`
//!   `lib/` must hold only plain files and folders: a symbolic link (or
//!   anything else) is refused, since the digest covers file contents only.
//!
//! On any difference the server must not start: a runtime that was changed
//! after the build, or swapped for another, is not the one that was tested.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context as _};
use sha2::{Digest, Sha256};

/// `VERSIONS.txt` as it was when this binary was built.
const VERSIONS: &str = include_str!("../../third_party/python-wasi/VERSIONS.txt");

/// The value `VERSIONS.txt` records for `key`.
fn recorded(key: &str) -> anyhow::Result<&'static str> {
    VERSIONS
        .lines()
        .find_map(|l| l.strip_prefix(key)?.strip_prefix(": "))
        .map(str::trim)
        .filter(|v| v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()))
        .with_context(|| format!("this build's VERSIONS.txt records no {key}"))
}

/// What `VERSIONS.txt` records for our runtime: `python.wasm`'s SHA-256 and
/// the standard library's digest.
pub fn recorded_runtime() -> anyhow::Result<(&'static str, &'static str)> {
    Ok((
        recorded("build_wasm_sha256")?,
        recorded("build_stdlib_sha256")?,
    ))
}

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn file_sha256(path: &Path) -> anyhow::Result<String> {
    let bytes =
        std::fs::read(path).with_context(|| format!("could not read {}", path.display()))?;
    Ok(hex(&Sha256::digest(&bytes)))
}

/// The standard library's digest (see the module doc): the SHA-256 of its
/// `sha256sum` manifest. Fails on a name `sha256sum` would escape.
pub fn stdlib_digest(lib: &Path) -> anyhow::Result<String> {
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    let mut todo = vec![(lib.to_path_buf(), String::from("."))];
    while let Some((dir, rel)) = todo.pop() {
        for e in
            std::fs::read_dir(&dir).with_context(|| format!("could not read {}", dir.display()))?
        {
            let e = e?;
            let name = e.file_name();
            let Some(name) = name.to_str() else {
                bail!("{} has a name that is not UTF-8", dir.display());
            };
            if name.contains(['\\', '\n', '\r']) {
                bail!(
                    "{} has a name with a backslash or a line break",
                    dir.display()
                );
            }
            let path = e.path();
            let child = format!("{rel}/{name}");
            let kind = e.file_type()?;
            // Fails closed: the guest's preopen would follow a link the
            // digest can't vouch for, so only plain files and folders.
            if kind.is_dir() {
                todo.push((path, child));
            } else if kind.is_file() {
                files.push((child, path));
            } else if kind.is_symlink() {
                bail!(
                    "{} is a symbolic link; the runtime must have none",
                    path.display()
                );
            } else {
                bail!("{} is not a plain file or folder", path.display());
            }
        }
    }
    files.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut manifest = Sha256::new();
    for (rel, path) in &files {
        manifest.update(format!("{}  {rel}\n", file_sha256(path)?).as_bytes());
    }
    Ok(hex(&manifest.finalize()))
}

/// Refuses a runtime in `runtime_dir` that isn't the one `VERSIONS.txt`
/// records: `python.wasm` by its SHA-256, `lib/` by its digest.
pub fn verify_runtime(runtime_dir: &Path) -> anyhow::Result<()> {
    let (wasm_want, lib_want) = recorded_runtime()?;
    let wasm = runtime_dir.join("python.wasm");
    if !wasm.is_file() {
        bail!(
            "the Python sandbox runtime is missing: there is no {} ({})",
            wasm.display(),
            super::FETCH_HINT
        );
    }
    let got = file_sha256(&wasm)?;
    if got != wasm_want {
        bail!(
            "the Python sandbox runtime is not the one this build records: {} has SHA-256 {got}, \
             VERSIONS.txt records {wasm_want}",
            wasm.display()
        );
    }
    let lib = runtime_dir.join("lib");
    let got = stdlib_digest(&lib)?;
    if got != lib_want {
        bail!(
            "the Python sandbox runtime's standard library is not the one this build records: \
             {} has digest {got}, VERSIONS.txt records {lib_want}",
            lib.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_records_our_runtime() {
        let (wasm, lib) = recorded_runtime().unwrap();
        assert_eq!(
            wasm,
            "46e657bfe43ea739a1c540d0418e43b2375dd9fc2cbb3bb09d7196925d6bd870"
        );
        assert_eq!(lib.len(), 64);
    }

    /// The digest is `sha256sum`'s manifest, hashed: checked against the
    /// shell pipeline's result for a small tree, worked out by hand.
    #[test]
    fn stdlib_digest_matches_the_shell_pipeline() {
        let t = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(t.path().join("b/c")).unwrap();
        std::fs::write(t.path().join("a.py"), "x").unwrap();
        std::fs::write(t.path().join("b/c/d.py"), "").unwrap();
        std::fs::write(t.path().join("B.py"), "y\n").unwrap();
        let line = |data: &[u8], p: &str| format!("{}  {p}\n", hex(&Sha256::digest(data)));
        // C-locale order: "./B.py" < "./a.py" < "./b/c/d.py".
        let manifest = line(b"y\n", "./B.py") + &line(b"x", "./a.py") + &line(b"", "./b/c/d.py");
        assert_eq!(
            stdlib_digest(t.path()).unwrap(),
            hex(&Sha256::digest(manifest.as_bytes()))
        );
        // A name holding `\`, refused: only where a file name can hold one
        // (on Windows `\` separates folders, so no such file exists).
        #[cfg(unix)]
        {
            std::fs::write(t.path().join("bad\\name"), "").unwrap();
            assert!(stdlib_digest(t.path()).is_err());
            std::fs::remove_file(t.path().join("bad\\name")).unwrap();
            stdlib_digest(t.path()).unwrap();
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("a.py", t.path().join("b/link.py")).unwrap();
            let e = stdlib_digest(t.path()).unwrap_err().to_string();
            assert!(e.contains("is a symbolic link"), "{e}");
        }
    }

    #[test]
    fn a_changed_runtime_is_refused() {
        let t = tempfile::tempdir().unwrap();
        std::fs::write(t.path().join("python.wasm"), "not ours").unwrap();
        std::fs::create_dir(t.path().join("lib")).unwrap();
        let e = verify_runtime(t.path()).unwrap_err().to_string();
        assert!(e.contains("python.wasm has SHA-256"), "{e}");
        assert!(e.contains("46e657bf"), "{e}");
    }
}
