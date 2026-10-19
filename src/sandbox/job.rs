//! One sandboxed run's inputs, and how they are written into its scratch
//! directory before the guest starts.

use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use crate::accounts::files::{MAX_FILE_BYTES, MAX_LESSON_BYTES};
use crate::check::files::safe_join_existing;

/// The guest directories a job may mount.
pub const WORK: &str = "/work";
pub const MODULE: &str = "/module";
pub const RUNNER: &str = "/runner";
/// One SQL run's own inputs: its seed and query (`sqlrun.py`).
pub const JOB: &str = "/job";

/// Module inputs (`/module`, `/runner` and `/job`): at most this many bytes in all…
pub const MAX_MODULE_INPUT_BYTES: usize = 4 * 1024 * 1024;
/// …and at most this many files in all the run's mounts together (Q6).
pub const MAX_INPUT_FILES: usize = 256;

/// One program to run in the sandbox.
#[derive(Debug, Clone)]
pub struct Job {
    /// The guest's whole argv, the program name first (conventionally
    /// `"python"`), e.g. `["python", "/work/main.py"]`. Name the script by
    /// its guest path: CPython makes a relative one absolute against WASI's
    /// `/` before the program moves to `/work`.
    pub argv: Vec<String>,
    /// Extra guest variables. Only `MODULE_DIR` and `LESSON_DIR` are
    /// accepted; the sandbox sets everything else itself.
    pub env: Vec<(String, String)>,
    pub mounts: Vec<Mount>,
    /// The CPU deadline. The sandbox caps it, and allows a further 2 s of
    /// wall-clock time for a guest blocked in a host call.
    pub deadline: Duration,
}

/// Files the guest sees under `guest`, copied into the run's own scratch
/// directory. Names are relative, `/`-separated paths.
#[derive(Debug, Clone)]
pub struct Mount {
    /// `"/work"`, `"/module"`, `"/runner"` or `"/job"`.
    pub guest: &'static str,
    pub files: Vec<(String, Vec<u8>)>,
    /// Only `/work` may be writable.
    pub writable: bool,
}

/// A mount, written out on the host.
pub(crate) struct Written {
    pub host: PathBuf,
    pub guest: &'static str,
    pub writable: bool,
}

/// Writes each mount into `run_dir/<name>` and returns where it went. The
/// error is a reason; the caller removes `run_dir` either way.
pub(crate) fn write_mounts(run_dir: &Path, mounts: &[Mount]) -> Result<Vec<Written>, String> {
    let mut out: Vec<Written> = Vec::new();
    let mut module_bytes = 0usize;
    let files: usize = mounts.iter().map(|m| m.files.len()).sum();
    if files > MAX_INPUT_FILES {
        return Err(format!(
            "the run's inputs are {files} files; the most is {MAX_INPUT_FILES}"
        ));
    }
    for m in mounts {
        let (name, may_write) = match m.guest {
            WORK => ("work", true),
            MODULE => ("module", false),
            RUNNER => ("runner", false),
            JOB => ("job", false),
            other => return Err(format!("the sandbox has no mount point {other}")),
        };
        if out.iter().any(|w| w.guest == m.guest) {
            return Err(format!("{} is mounted twice", m.guest));
        }
        if m.writable && !may_write {
            return Err(format!("{} must be read-only", m.guest));
        }
        let bytes: usize = m.files.iter().map(|(_, b)| b.len()).sum();
        if m.guest == WORK {
            if let Some((n, _)) = m.files.iter().find(|(_, b)| b.len() > MAX_FILE_BYTES) {
                return Err(format!("{n} is larger than {} KiB", MAX_FILE_BYTES / 1024));
            }
            if bytes > MAX_LESSON_BYTES {
                return Err(format!(
                    "the working files come to more than {} MiB",
                    MAX_LESSON_BYTES / (1024 * 1024)
                ));
            }
        } else {
            module_bytes += bytes;
            if module_bytes > MAX_MODULE_INPUT_BYTES {
                return Err(format!(
                    "the lesson's inputs come to more than {} MiB",
                    MAX_MODULE_INPUT_BYTES / (1024 * 1024)
                ));
            }
        }
        let host = run_dir.join(name);
        fs::create_dir(&host).map_err(|e| format!("could not make {}: {e}", m.guest))?;
        for (rel, data) in &m.files {
            write_one(&host, rel, data).map_err(|e| format!("{}/{rel}: {e}", m.guest))?;
        }
        out.push(Written {
            host,
            guest: m.guest,
            writable: m.writable,
        });
    }
    Ok(out)
}

/// Reads one file the guest left in a mount folder (`rel` inside
/// `mount_dir`), at most `max` bytes. A guest can make links, for example
/// `/work/up -> ..`, which point at other runs' folders once seen from the
/// host. So this refuses a link anywhere on the path, opens without
/// following one (`O_NOFOLLOW`), and refuses anything but a regular file.
/// Any host-side read of a run's files must go through it.
pub fn read_back(mount_dir: &Path, rel: &str, max: usize) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let path = safe_join_existing(mount_dir, rel)?;
    let mut o = fs::OpenOptions::new();
    o.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut o, libc::O_NOFOLLOW);
    let f = o.open(&path).map_err(|e| format!("{rel}: {e}"))?;
    let m = f.metadata().map_err(|e| format!("{rel}: {e}"))?;
    if !m.is_file() {
        return Err(format!("{rel} is not a regular file"));
    }
    let mut out = Vec::new();
    f.take(max as u64 + 1)
        .read_to_end(&mut out)
        .map_err(|e| format!("{rel}: {e}"))?;
    if out.len() > max {
        return Err(format!("{rel} is larger than {max} bytes"));
    }
    Ok(out)
}

/// Refuses `..`, absolute names, empty names and symbolic links on the way,
/// and never overwrites: two entries with the same name are an error.
fn write_one(base: &Path, rel: &str, data: &[u8]) -> Result<(), String> {
    if rel.is_empty() || rel.contains('\0') || rel.contains('\\') {
        return Err("not a usable file name".into());
    }
    for c in Path::new(rel).components() {
        match c {
            Component::Normal(_) | Component::CurDir => {}
            Component::ParentDir => return Err("the name contains ..".into()),
            Component::RootDir | Component::Prefix(_) => {
                return Err("the name must be relative".into())
            }
        }
    }
    let path = safe_join_existing(base, rel)?;
    if path == base {
        return Err("not a usable file name".into());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    // Checked again now the folders exist: nothing on the way is a link.
    safe_join_existing(base, rel)?;
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| e.to_string())?;
    f.write_all(data).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mount(guest: &'static str, files: &[(&str, &[u8])], writable: bool) -> Mount {
        Mount {
            guest,
            files: files
                .iter()
                .map(|(n, b)| (n.to_string(), b.to_vec()))
                .collect(),
            writable,
        }
    }

    fn try_write(m: Mount) -> Result<(), String> {
        let d = tempfile::tempdir().unwrap();
        write_mounts(d.path(), &[m]).map(|_| ())
    }

    #[test]
    fn writes_nested_files() {
        let d = tempfile::tempdir().unwrap();
        let w = write_mounts(
            d.path(),
            &[mount(
                MODULE,
                &[("_lib/a.py", b"x"), ("c/l/check.py", b"y")],
                false,
            )],
        )
        .unwrap();
        assert_eq!(w[0].guest, MODULE);
        assert_eq!(
            fs::read(d.path().join("module/c/l/check.py")).unwrap(),
            b"y"
        );
    }

    #[test]
    fn refuses_unsafe_names() {
        for bad in ["../x", "a/../../x", "a/../b", "/etc/x", "", ".", "a\\b"] {
            let r = try_write(mount(WORK, &[(bad, b"x")], true));
            assert!(r.is_err(), "{bad:?} was accepted");
        }
    }

    #[test]
    fn refuses_duplicates_and_file_dir_clashes() {
        assert!(try_write(mount(WORK, &[("a", b"1"), ("a", b"2")], true)).is_err());
        assert!(try_write(mount(WORK, &[("a", b"1"), ("a/b", b"2")], true)).is_err());
    }

    #[test]
    fn refuses_unknown_twice_mounted_and_writable_module() {
        assert!(try_write(mount("/etc", &[], false)).is_err());
        assert!(try_write(mount(MODULE, &[], true)).is_err());
        assert!(try_write(mount(RUNNER, &[], true)).is_err());
        assert!(try_write(mount(JOB, &[], true)).is_err());
        let d = tempfile::tempdir().unwrap();
        let twice = [mount(WORK, &[], true), mount(WORK, &[], true)];
        assert!(write_mounts(d.path(), &twice).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn read_back_never_follows_a_link() {
        use std::os::unix::fs::symlink;
        let d = tempfile::tempdir().unwrap();
        let work = d.path().join("work");
        fs::create_dir_all(work.join("sub")).unwrap();
        fs::write(work.join("sub/ok.txt"), "mine").unwrap();
        fs::write(d.path().join("secret"), "another run's").unwrap();
        // What a guest could leave behind.
        symlink("..", work.join("up")).unwrap();
        symlink("../secret", work.join("file-link")).unwrap();
        symlink(d.path(), work.join("abs")).unwrap();
        assert_eq!(read_back(&work, "sub/ok.txt", 100).unwrap(), b"mine");
        for bad in [
            "up/secret",
            "file-link",
            "abs/secret",
            "sub",
            "../secret",
            "/etc/hosts",
        ] {
            assert!(read_back(&work, bad, 100).is_err(), "{bad} was read");
        }
        assert!(read_back(&work, "sub/ok.txt", 3).is_err(), "over the cap");
    }

    #[test]
    fn the_file_cap_is_for_the_whole_run() {
        let files = |n: usize| -> Vec<(String, Vec<u8>)> {
            (0..n).map(|i| (format!("f{i}"), Vec::new())).collect()
        };
        let d = tempfile::tempdir().unwrap();
        let r = write_mounts(
            d.path(),
            &[
                Mount {
                    guest: WORK,
                    files: files(100),
                    writable: true,
                },
                Mount {
                    guest: MODULE,
                    files: files(100),
                    writable: false,
                },
                Mount {
                    guest: RUNNER,
                    files: files(57),
                    writable: false,
                },
            ],
        );
        assert!(r.err().expect("257 files in all").contains("256"));
        let d = tempfile::tempdir().unwrap();
        let ok = write_mounts(
            d.path(),
            &[
                Mount {
                    guest: WORK,
                    files: files(100),
                    writable: true,
                },
                Mount {
                    guest: MODULE,
                    files: files(156),
                    writable: false,
                },
            ],
        );
        assert!(ok.is_ok());
    }

    #[test]
    fn enforces_the_input_caps() {
        let big = vec![0u8; MAX_FILE_BYTES + 1];
        assert!(try_write(mount(WORK, &[("a", &big)], true)).is_err());
        let ok = vec![0u8; MAX_FILE_BYTES];
        let nine: Vec<(String, Vec<u8>)> = (0..9).map(|i| (format!("f{i}"), ok.clone())).collect();
        let r = try_write(Mount {
            guest: WORK,
            files: nine,
            writable: true,
        });
        assert!(r.unwrap_err().contains("2 MiB"));
        let many: Vec<(String, Vec<u8>)> = (0..=MAX_INPUT_FILES)
            .map(|i| (format!("f{i}"), Vec::new()))
            .collect();
        let r = try_write(Mount {
            guest: MODULE,
            files: many,
            writable: false,
        });
        assert!(r.unwrap_err().contains("256"));
        let mib = vec![0u8; 1024 * 1024];
        let d = tempfile::tempdir().unwrap();
        let r = write_mounts(
            d.path(),
            &[
                Mount {
                    guest: MODULE,
                    files: (0..3).map(|i| (format!("m{i}"), mib.clone())).collect(),
                    writable: false,
                },
                Mount {
                    guest: RUNNER,
                    files: (0..2).map(|i| (format!("r{i}"), mib.clone())).collect(),
                    writable: false,
                },
            ],
        );
        assert!(r.err().unwrap().contains("4 MiB"));
    }
}
