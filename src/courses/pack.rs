//! `trainer pack` (Plan 2e.1): module folders written as one course
//! package, the `.zip` an upload or a GitHub import takes. The server
//! ships with no courses, so this is how a course on disk (the repo's
//! `modules/`, an author's folder) gets onto it.
//!
//! Each folder must pass `validate` first. Its files are the ones a sync
//! bundle carries ([`crate::sync::bundle::files`]): dotfiles (`.DS_Store`
//! and the like; a solution's `.removed` list is kept) and `__pycache__/`
//! are left out, as the package reader would skip them. A symbolic link
//! refuses the folder, as the package reader would refuse it. Each course
//! goes in the zip under a folder named by its id, written by the
//! starter's deterministic writer ([`super::starter::write_zip`]), and the
//! result is read back with [`super::package::read`] before it is
//! returned, so a package `pack` makes is one the server's reader takes.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::{package, starter};

/// What [`pack`] made.
#[derive(Debug)]
pub struct Packed {
    /// The zip's bytes.
    pub zip: Vec<u8>,
    /// Each course's id and version, in the order given.
    pub courses: Vec<(String, String)>,
    /// How many files the package holds.
    pub files: usize,
}

/// The first symbolic link under `dir`, outside the folders a bundle
/// leaves out (dotfiles and `__pycache__/`).
fn first_link(dir: &Path) -> std::io::Result<Option<PathBuf>> {
    for e in fs::read_dir(dir)? {
        let e = e?;
        let name = e.file_name();
        let name = name.to_string_lossy();
        if name == "__pycache__" {
            continue;
        }
        let t = e.file_type()?;
        if t.is_symlink() {
            return Ok(Some(e.path()));
        }
        if t.is_dir() && !name.starts_with('.') {
            if let Some(p) = first_link(&e.path())? {
                return Ok(Some(p));
            }
        }
    }
    Ok(None)
}

/// The package of the module folders `dirs` (see the module docs), or why
/// not, naming the folder.
pub fn pack(dirs: &[PathBuf]) -> Result<Packed, String> {
    if dirs.is_empty() {
        return Err("name at least one module folder".into());
    }
    let mut entries = Vec::new();
    let mut courses = Vec::new();
    let mut seen = HashSet::new();
    for dir in dirs {
        let shown = dir.display();
        let report = crate::validate::validate_module(dir);
        if let Some(why) = &report.refused {
            return Err(format!("{shown}: {why}"));
        }
        if !report.diagnostics.is_empty() {
            let lines: Vec<String> = report.diagnostics.iter().map(|d| d.to_string()).collect();
            return Err(format!(
                "{shown} doesn't validate ({} problems), so it isn't packed:\n{}",
                lines.len(),
                lines.join("\n")
            ));
        }
        match first_link(dir) {
            Ok(None) => {}
            Ok(Some(p)) => {
                return Err(format!(
                    "{} is a symbolic link, which a course package can't hold",
                    p.display()
                ))
            }
            Err(e) => return Err(format!("{shown}: cannot read the folder: {e}")),
        }
        let m = crate::module::load_module(dir).map_err(|d| {
            let lines: Vec<String> = d.iter().map(|d| d.to_string()).collect();
            format!("{shown} doesn't load: {}", lines.join("; "))
        })?;
        if !seen.insert(m.id.to_ascii_lowercase()) {
            return Err(format!(
                "{shown}: the id {} is given twice; a package holds each course once",
                m.id
            ));
        }
        let files = crate::sync::bundle::files(&m).map_err(|e| format!("{shown}: {e}"))?;
        for (rel, path, _) in files {
            let bytes = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            entries.push((format!("{}/{rel}", m.id), bytes));
        }
        courses.push((m.id.clone(), m.version.clone()));
    }
    let files = entries.len();
    let zip = starter::write_zip(entries);
    // The server's own reader is the judge: the caps, paths and layout.
    let read = package::read(&zip).map_err(|d| {
        let lines: Vec<String> = d.iter().map(|d| d.to_string()).collect();
        format!(
            "the package would be refused on import:\n{}",
            lines.join("\n")
        )
    })?;
    let got: Vec<(String, String)> = read
        .bundles
        .iter()
        .map(|b| (b.id.clone(), b.version.clone()))
        .collect();
    let mut want = courses.clone();
    let mut have = got;
    want.sort();
    have.sort();
    if want != have {
        return Err(format!(
            "the package reads back as {have:?}, not the courses packed ({want:?})"
        ));
    }
    let skipped: Vec<&String> = read
        .skipped
        .iter()
        .chain(read.bundles.iter().flat_map(|b| &b.skipped))
        .collect();
    if !skipped.is_empty() {
        return Err(format!(
            "the package reader would leave out {skipped:?}; this is a bug in pack"
        ));
    }
    Ok(Packed {
        zip,
        courses,
        files,
    })
}

/// [`pack`], written to `out` (through a temporary file beside it, so a
/// failed write leaves no half package). The line to print.
/// An `--out` inside one of the module folders is refused: the next pack
/// of that folder would carry the package itself.
pub fn pack_to(dirs: &[PathBuf], out: &Path) -> Result<String, String> {
    let dir = match out.parent() {
        Some(d) if !d.as_os_str().is_empty() => d.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let out_dir =
        fs::canonicalize(&dir).map_err(|e| format!("cannot write in {}: {e}", dir.display()))?;
    for d in dirs {
        if let Ok(real) = fs::canonicalize(d) {
            if out_dir.starts_with(&real) {
                return Err(format!(
                    "--out {} is inside the module folder {}: write the package outside it",
                    out.display(),
                    d.display()
                ));
            }
        }
    }
    let p = pack(dirs)?;
    let mut tmp = tempfile::NamedTempFile::new_in(&dir)
        .map_err(|e| format!("cannot write in {}: {e}", dir.display()))?;
    use std::io::Write;
    tmp.write_all(&p.zip)
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|e| format!("cannot write {}: {e}", out.display()))?;
    tmp.persist(out)
        .map_err(|e| format!("cannot write {}: {}", out.display(), e.error))?;
    let names: Vec<String> = p.courses.iter().map(|(i, v)| format!("{i} {v}")).collect();
    Ok(format!(
        "packed {} course{} ({}) into {}: {} files, {} bytes",
        p.courses.len(),
        if p.courses.len() == 1 { "" } else { "s" },
        names.join(", "),
        out.display(),
        p.files,
        p.zip.len()
    ))
}
