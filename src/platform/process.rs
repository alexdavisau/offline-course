//! Ending a child together with everything it started, and asking whether a
//! process is alive and which terminal it is on. No absolute program paths:
//! Linux reads `/proc`, macOS finds `ps` on `PATH`.

use std::io;
use std::process::{Child, Command};
use std::time::Duration;

/// A spawned child and what it starts. On Unix: the child's process group
/// (the child leads it) and, when the child leads a session with its own
/// terminal (a pseudo-terminal's shell), every process on that terminal,
/// which takes in background jobs that job control moved to groups of their
/// own.
pub struct ProcessTree {
    inner: imp::Tree,
}

impl ProcessTree {
    /// Spawns `command` as the leader of a new tree (on Unix, a new process
    /// group), so `end` reaches its descendants too. Safe to call holding
    /// `crate::process::spawn_lock`: such a child leads no session, so no
    /// `ps` is run to find its terminal.
    pub fn spawn(command: &mut Command) -> io::Result<(Child, ProcessTree)> {
        imp::new_group(command);
        let child = command.spawn()?;
        let tree = ProcessTree::adopt(child.id());
        Ok((child, tree))
    }

    /// The tree of a child that something else spawned as a group or session
    /// leader, such as a pseudo-terminal's shell. Call it while the child is
    /// unreaped, so `pid` is still the child's own.
    pub fn adopt(pid: u32) -> ProcessTree {
        ProcessTree {
            inner: imp::Tree::new(pid),
        }
    }

    /// Ends the tree: SIGHUP on Unix, then SIGKILL once everything has gone
    /// or after `grace`, to the whole group and every process on the
    /// terminal. Waits up to `grace` again for them to die. The leader is
    /// left unreaped for its owner's `wait`, and its group is signalled only
    /// while it is unreaped, so a reused id is never hit; the caller must not
    /// reap it concurrently. Terminal processes are listed once, up front
    /// (the terminal is revoked when the leader exits), and each is
    /// re-signalled only while it is seen alive.
    pub fn end(&self, grace: Duration) {
        self.inner.end(grace)
    }
}

/// Whether `child` has exited. On Unix it is left unreaped (a zombie), so
/// its pid, which is also its tree's group id, cannot be reused before
/// [`ProcessTree::end`] has run.
pub fn has_exited(child: &mut Child) -> io::Result<bool> {
    imp::has_exited(child)
}

/// Whether a process with this pid exists (on Unix, `kill(pid, 0)`; an
/// unreaped zombie counts as alive).
pub fn is_alive(pid: u32) -> bool {
    imp::is_alive(pid)
}

/// The name of `pid`'s controlling terminal: `pts/N` or `ttyN` on Linux
/// (from `tty_nr` in `/proc/<pid>/stat`), `ttysNNN` on macOS (from `ps`).
/// `None` when it has none or cannot be read.
pub fn terminal_of(pid: u32) -> Option<String> {
    imp::terminal_of(pid)
}

/// The pids of the processes whose controlling terminal is `tty` (a name
/// as [`terminal_of`] gives it).
pub fn processes_on_terminal(tty: &str) -> Vec<u32> {
    imp::processes_on_terminal(tty)
}

/// Terminal names are `tty` plus letters and digits, or `pts/` plus digits.
#[cfg_attr(not(unix), allow(dead_code))]
fn valid_terminal_name(name: &str) -> bool {
    if let Some(n) = name.strip_prefix("pts/") {
        return !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    }
    name.starts_with("tty") && name.bytes().all(|b| b.is_ascii_alphanumeric())
}

#[cfg(unix)]
mod imp {
    use super::valid_terminal_name;
    use std::io;
    use std::process::{Child, Command};
    use std::time::{Duration, Instant};

    const POLL: Duration = Duration::from_millis(20);

    pub struct Tree {
        leader: u32,
        /// The leader's own terminal, if it leads a session that has one.
        tty: Option<String>,
    }

    /// Where the leader is: still running, exited but unreaped (its pid,
    /// and so its group id, still reserved), or reaped (or never ours).
    #[derive(PartialEq)]
    enum Leader {
        Running,
        Exited,
        Gone,
    }

    impl Tree {
        pub fn new(pid: u32) -> Tree {
            // Only a session leader's terminal is its own: any other child
            // shares the app's terminal, whose processes are not the tree's.
            let leads_session = to_pid(pid).is_some_and(|p| {
                // SAFETY: getsid takes a plain integer and has no memory effects.
                unsafe { libc::getsid(p) == p }
            });
            Tree {
                leader: pid,
                tty: if leads_session {
                    super::terminal_of(pid)
                } else {
                    None
                },
            }
        }

        fn leader(&self) -> Leader {
            match exited_unreaped(self.leader) {
                Ok(false) => Leader::Running,
                Ok(true) => Leader::Exited,
                Err(_) => Leader::Gone,
            }
        }

        pub fn end(&self, grace: Duration) {
            let mut jobs = self
                .tty
                .as_deref()
                .map(super::processes_on_terminal)
                .unwrap_or_default();
            jobs.retain(|&p| p != self.leader);
            for signal in [libc::SIGHUP, libc::SIGKILL] {
                if self.leader() != Leader::Gone {
                    signal_group(self.leader, signal);
                }
                jobs.retain(|&p| is_alive(p));
                for &p in &jobs {
                    signal_pid(p, signal);
                }
                let deadline = Instant::now() + grace;
                loop {
                    jobs.retain(|&p| is_alive(p));
                    if jobs.is_empty() && self.leader() != Leader::Running {
                        break;
                    }
                    if Instant::now() >= deadline {
                        break;
                    }
                    std::thread::sleep(POLL);
                }
            }
        }
    }

    /// Makes the child the leader of a new process group.
    pub fn new_group(command: &mut Command) {
        std::os::unix::process::CommandExt::process_group(command, 0);
    }

    pub fn has_exited(child: &mut Child) -> io::Result<bool> {
        exited_unreaped(child.id())
    }

    /// Whether our child `pid` has exited, without reaping it. An error
    /// (ECHILD) means it is not an unreaped child of ours.
    fn exited_unreaped(pid: u32) -> io::Result<bool> {
        loop {
            // SAFETY: `info` is a plain C struct that waitid fills in; zeroed
            // is a valid value for it, and si_pid stays 0 when nothing has exited.
            let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
            let flags = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
            // SAFETY: `info` is a valid, writable siginfo_t for the call.
            let r = unsafe { libc::waitid(libc::P_PID, pid as libc::id_t, &mut info, flags) };
            if r == 0 {
                // SAFETY: waitid succeeded, so si_pid is set (0 if still running).
                return Ok(unsafe { info.si_pid() } != 0);
            }
            let e = io::Error::last_os_error();
            if e.kind() != io::ErrorKind::Interrupted {
                return Err(e);
            }
        }
    }

    /// `pid` as a positive `pid_t`. Zero and negative values would address
    /// process groups in `kill`, so they are refused.
    fn to_pid(pid: u32) -> Option<libc::pid_t> {
        libc::pid_t::try_from(pid).ok().filter(|&p| p > 0)
    }

    pub fn is_alive(pid: u32) -> bool {
        let Some(pid) = to_pid(pid) else {
            return false;
        };
        // SAFETY: kill takes plain integers; signal 0 only checks existence.
        let r = unsafe { libc::kill(pid, 0) };
        // EPERM: it exists but belongs to someone else.
        r == 0 || io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
    }

    /// "No such process" is an expected outcome, so the result is ignored.
    fn signal_pid(pid: u32, signal: libc::c_int) {
        if let Some(pid) = to_pid(pid) {
            // SAFETY: kill takes plain integers and has no memory effects.
            let _ = unsafe { libc::kill(pid, signal) };
        }
    }

    /// A group with nothing left in it but the unreaped leader may answer
    /// ESRCH (or EPERM on macOS); either way there is nothing more to end.
    fn signal_group(pgid: u32, signal: libc::c_int) {
        // Group 1 would be init's; never ours.
        if let Some(pgid) = to_pid(pgid).filter(|&p| p > 1) {
            // SAFETY: killpg takes plain integers and has no memory effects.
            let _ = unsafe { libc::killpg(pgid, signal) };
        }
    }

    #[cfg(target_os = "linux")]
    pub fn terminal_of(pid: u32) -> Option<String> {
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        let name = terminal_name(stat_tty_nr(&stat)?)?;
        valid_terminal_name(&name).then_some(name)
    }

    /// `tty_nr`, the fifth field after the command name; that name is in
    /// parentheses and may itself contain spaces and parentheses.
    #[cfg(target_os = "linux")]
    fn stat_tty_nr(stat: &str) -> Option<u32> {
        let rest = &stat[stat.rfind(')')? + 1..];
        let nr: i64 = rest.split_whitespace().nth(4)?.parse().ok()?;
        u32::try_from(nr).ok()
    }

    /// The `/dev` name of a terminal device number, as `ps` would print it:
    /// Unix 98 pseudo-terminals (majors 136 to 143) and virtual consoles and
    /// serial ports (major 4). Anything else, including 0 (no terminal), is
    /// `None`.
    #[cfg(target_os = "linux")]
    fn terminal_name(dev: u32) -> Option<String> {
        let major = (dev >> 8) & 0xfff;
        let minor = (dev & 0xff) | ((dev >> 12) & 0xfff00);
        match major {
            136..=143 => Some(format!("pts/{}", (major - 136) * 256 + minor)),
            4 if minor < 64 => Some(format!("tty{minor}")),
            4 => Some(format!("ttyS{}", minor - 64)),
            _ => None,
        }
    }

    #[cfg(target_os = "linux")]
    pub fn processes_on_terminal(tty: &str) -> Vec<u32> {
        let Ok(entries) = std::fs::read_dir("/proc") else {
            return Vec::new();
        };
        entries
            .filter_map(|e| e.ok()?.file_name().to_str()?.parse::<u32>().ok())
            .filter(|&pid| terminal_of(pid).as_deref() == Some(tty))
            .collect()
    }

    /// Runs `ps` (found on `PATH`) with `args`. Its stdout pipe is created
    /// under the spawn lock (see `crate::process::spawn_lock`), which is
    /// released before the output is read.
    #[cfg(not(target_os = "linux"))]
    fn ps(args: &[&str]) -> Option<String> {
        use std::process::Stdio;
        let child = {
            let _spawned = crate::process::spawn_lock();
            Command::new("ps")
                .args(args)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .ok()?
        };
        let out = child.wait_with_output().ok()?;
        Some(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    #[cfg(not(target_os = "linux"))]
    pub fn terminal_of(pid: u32) -> Option<String> {
        let out = ps(&["-o", "tty=", "-p", &pid.to_string()])?;
        let name = out.trim().to_string();
        valid_terminal_name(&name).then_some(name)
    }

    /// `ps` rather than `pgrep -t`, which matches nothing on current macOS.
    #[cfg(not(target_os = "linux"))]
    pub fn processes_on_terminal(tty: &str) -> Vec<u32> {
        let Some(out) = ps(&["-ax", "-o", "pid=,tty="]) else {
            return Vec::new();
        };
        out.lines()
            .filter_map(|line| {
                let mut cols = line.split_whitespace();
                let (pid, t) = (cols.next()?, cols.next()?);
                (t == tty).then(|| pid.parse().ok()).flatten()
            })
            .collect()
    }

    #[cfg(all(test, target_os = "linux"))]
    mod tests {
        use super::*;

        #[test]
        fn tty_nr_after_a_command_name_with_spaces_and_parens() {
            let stat = "42 (a b) (c)) S 1 42 42 34820 42 4194560";
            assert_eq!(stat_tty_nr(stat), Some(34820));
        }

        #[test]
        fn terminal_names_from_device_numbers() {
            assert_eq!(terminal_name(0), None);
            // 136:4 and 136:300 (minor's high bits sit above the major).
            assert_eq!(terminal_name((136 << 8) | 4).as_deref(), Some("pts/4"));
            let big = (136 << 8) | (300 & 0xff) | ((300 & !0xff) << 12);
            assert_eq!(terminal_name(big).as_deref(), Some("pts/300"));
            assert_eq!(terminal_name((4 << 8) | 2).as_deref(), Some("tty2"));
            assert_eq!(terminal_name((4 << 8) | 65).as_deref(), Some("ttyS1"));
            assert_eq!(terminal_name(5 << 8), None);
        }
    }
}

/// A stub that compiles until the Windows half (Job Objects) lands: it ends
/// nothing itself, so callers also kill their direct child, and it knows of
/// no terminals.
#[cfg(windows)]
mod imp {
    use std::io;
    use std::process::{Child, Command};
    use std::time::Duration;

    pub struct Tree;

    impl Tree {
        pub fn new(_pid: u32) -> Tree {
            Tree
        }

        pub fn end(&self, _grace: Duration) {}
    }

    pub fn new_group(_command: &mut Command) {}

    pub fn has_exited(child: &mut Child) -> io::Result<bool> {
        child.try_wait().map(|s| s.is_some())
    }

    pub fn is_alive(_pid: u32) -> bool {
        false
    }

    pub fn terminal_of(_pid: u32) -> Option<String> {
        None
    }

    pub fn processes_on_terminal(_tty: &str) -> Vec<u32> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::valid_terminal_name;

    #[test]
    fn terminal_names_accepted() {
        for ok in ["pts/0", "pts/12", "ttys012", "tty1", "ttyS0"] {
            assert!(valid_terminal_name(ok), "{ok}");
        }
        for bad in ["", "?", "pts/", "pts/a", "console", "tty/1", "-"] {
            assert!(!valid_terminal_name(bad), "{bad}");
        }
    }
}
