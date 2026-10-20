//! Where imported courses live on disk (Plan 2e): `{data}/courses/` (0700),
//! one `<id>/` folder (0755) per course and one immutable `<version>/`
//! folder per installed version. An install is staged in
//! `{data}/courses/.staging-<uuid>/`, vetted there, and only then renamed
//! into place, so a version folder is either whole or absent; until
//! `cm_courses` points at it, nothing loads it.

use std::path::{Path, PathBuf};

use crate::check::files::safe_join_existing;
use crate::diag::Diagnostic;
use crate::sync::bundle::{self, Staged};

/// `{data}/courses`, made a real folder (0700) if it isn't one: never a link.
fn root(data_dir: &Path) -> Result<PathBuf, String> {
    let root = safe_join_existing(data_dir, "courses")?;
    debug_assert_eq!(root, crate::module::courses_dir(data_dir));
    bundle::ensure_dir(&root, 0o700)?;
    Ok(root)
}

fn refusal(name: String, message: String) -> Vec<Diagnostic> {
    vec![Diagnostic {
        file: PathBuf::from(name),
        line: None,
        message,
    }]
}

/// Where version `version` of course `id` lives once committed.
pub fn version_dir(data_dir: &Path, id: &str, version: &str) -> PathBuf {
    crate::module::courses_dir(data_dir).join(id).join(version)
}

/// Stages `id@version` from decoded `files` under `{data}/courses/`
/// ([`bundle::stage_into`]): checked, unpacked, loaded and checked
/// statically, and not loaded by anything.
pub fn stage(
    data_dir: &Path,
    id: &str,
    version: &str,
    files: &[(String, Vec<u8>)],
) -> Result<Staged, Vec<Diagnostic>> {
    let root = root(data_dir).map_err(|m| refusal(format!("{id}@{version}"), m))?;
    bundle::stage_into(&root, id, version, files)
}

/// Moves a course staged by [`stage`] to `{data}/courses/<id>/<version>/`,
/// making `{data}/courses/<id>/` (0755) first, and returns that folder. A
/// version already in place is refused, never overwritten.
pub fn commit(staged: Staged, data_dir: &Path) -> Result<PathBuf, Vec<Diagnostic>> {
    let (id, version) = (staged.module().id.clone(), staged.module().version.clone());
    let refuse = |m: String| refusal(format!("{id}@{version}"), m);
    let root = root(data_dir).map_err(refuse)?;
    // A rename only stays atomic within one folder tree.
    if staged.path().parent() != Some(root.as_path()) {
        return Err(refuse(format!(
            "{id}@{version} wasn't staged in {}",
            root.display()
        )));
    }
    let id_dir = safe_join_existing(&root, &id).map_err(refuse)?;
    bundle::ensure_dir(&id_dir, 0o755).map_err(refuse)?;
    let target = safe_join_existing(&id_dir, &version).map_err(refuse)?;
    staged.commit(&target)
}

/// Refuses `{data}/courses`, or any course or version folder in it, that
/// is a symbolic link: imported code is only ever where the server put it.
/// `serve` runs this before it loads anything.
pub fn check_no_links(data_dir: &Path) -> anyhow::Result<()> {
    use anyhow::bail;
    let root = crate::module::courses_dir(data_dir);
    let link = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink());
    if link(&root) {
        bail!(
            "{} is a symbolic link; imported courses must be in a real folder",
            root.display()
        );
    }
    let Ok(ids) = std::fs::read_dir(&root) else {
        return Ok(());
    };
    for id in ids {
        let id = id?.path();
        if link(&id) {
            bail!(
                "{} is a symbolic link; a course folder must be real",
                id.display()
            );
        }
        if !id.is_dir() {
            continue;
        }
        for v in std::fs::read_dir(&id)? {
            let v = v?.path();
            if link(&v) {
                bail!(
                    "{} is a symbolic link; a version folder must be real",
                    v.display()
                );
            }
        }
    }
    Ok(())
}
