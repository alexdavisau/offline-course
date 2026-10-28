//! Ending a child together with everything it started, and asking whether a
//! process is alive and which terminal it is on. No absolute program paths:
//! Linux reads `/proc`, macOS finds `ps` on `PATH`.

use std::io;
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// A spawned child and what it starts. On Unix: the child's process group
/// (the child leads it) and, when the child leads a session with its own
/// terminal (a pseudo-terminal's shell), every process on that terminal,
/// which takes in background jobs that job control moved to groups of their
/// own.
///
/// The owner of the leader's `Child` handle reaps it, and must call
/// [`ProcessTree::mark_reaped`] as soon as that handle reports an exit
/// status (from `wait` or `try_wait`). Once marked, `end` never signals the
/// leader's group again: the kernel may already have given that id to an
/// unrelated process.
pub struct ProcessTree {
    inner: imp::Tree,
    reaped: AtomicBool,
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
            reaped: AtomicBool::new(false),
        }
    }

    /// Records that the leader has been reaped (its `Child` handle reported
    /// an exit status), so its group id is no longer ours to signal.
    pub fn mark_reaped(&self) {
        self.reaped.store(true, Ordering::SeqCst);
    }

    /// Whether `child`, this tree's leader, has exited. On Unix it is left
    /// unreaped (a zombie), so its pid, which is also the group id, stays
    /// reserved until `end` has run; where the OS reaps it here, the tree is
    /// marked reaped.
    pub fn has_exited(&self, child: &mut Child) -> io::Result<bool> {
        let (exited, reaped) = imp::has_exited(child)?;
        if reaped {
            self.mark_reaped();
        }
        Ok(exited)
    }

    /// Ends the tree: SIGHUP on Unix, then SIGKILL once everything has gone
    /// or after `grace`, to the whole group and every process on the
    /// terminal; with a zero `grace`, SIGKILL follows SIGHUP at once. Waits
    /// up to `grace` again for them to die. The leader is left unreaped for
    /// its owner's `wait`. Its group is signalled only while the tree is not
    /// marked reaped and the leader is still an unreaped child of ours, so a
    /// reused id is never hit; the caller must not reap it concurrently.
    /// Terminal processes are listed once, up front (the terminal is revoked
    /// when the leader exits), and that half runs even after the reap: each
    /// is re-signalled only while it is still the same process (on Linux,
    /// the same start time). Our own process and process group are never
    /// signalled.
    pub fn end(&self, grace: Duration) {
        self.inner.end(grace, !self.reaped.load(Ordering::SeqCst))
    }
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

/// Terminal names are `tty` plus at least one letter or digit, or `pts/`
/// plus digits.
#[cfg_attr(not(unix), allow(dead_code))]
fn valid_terminal_name(name: &str) -> bool {
    if let Some(n) = name.strip_prefix("pts/") {
        return !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    }
    name.strip_prefix("tty")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_alphanumeric()))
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

        /// `group_allowed` is false once the owner has reaped the leader.
        fn leader(&self, group_allowed: bool) -> Leader {
            if !group_allowed {
                return Leader::Gone;
            }
            match exited_unreaped(self.leader) {
                Ok(false) => Leader::Running,
                Ok(true) => Leader::Exited,
                Err(_) => Leader::Gone,
            }
        }

        pub fn end(&self, grace: Duration, group_allowed: bool) {
            self.end_with(grace, group_allowed, &mut send);
        }

        /// `end`, with the signalling passed in so tests can record it.
        fn end_with(
            &self,
            grace: Duration,
            group_allowed: bool,
            signal_to: &mut dyn FnMut(Target, libc::c_int),
        ) {
            let me = std::process::id();
            let mut jobs = self
                .tty
                .as_deref()
                .map(jobs_on_terminal)
                .unwrap_or_default();
            jobs.retain(|j| j.pid != self.leader && j.pid != me);
            for signal in [libc::SIGHUP, libc::SIGKILL] {
                if self.leader(group_allowed) != Leader::Gone {
                    signal_to(Target::Group(self.leader), signal);
                }
                jobs.retain(Job::unchanged);
                for j in &jobs {
                    signal_to(Target::Pid(j.pid), signal);
                }
                let deadline = Instant::now() + grace;
                loop {
                    jobs.retain(Job::unchanged);
                    if jobs.is_empty() && self.leader(group_allowed) != Leader::Running {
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

    /// What a signal is sent to.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Target {
        Group(u32),
        Pid(u32),
    }

    fn send(target: Target, signal: libc::c_int) {
        match target {
            Target::Group(pgid) => signal_group(pgid, signal),
            Target::Pid(pid) => signal_pid(pid, signal),
        }
    }

    /// A process found on the terminal, with what identifies it beyond its
    /// pid (see `identity`).
    struct Job {
        pid: u32,
        identity: u64,
    }

    impl Job {
        /// Whether `pid` still names the same, living (or unreaped) process.
        fn unchanged(&self) -> bool {
            identity(self.pid) == Some(self.identity)
        }
    }

    /// Makes the child the leader of a new process group.
    pub fn new_group(command: &mut Command) {
        std::os::unix::process::CommandExt::process_group(command, 0);
    }

    /// Exited, and never reaped here.
    pub fn has_exited(child: &mut Child) -> io::Result<(bool, bool)> {
        Ok((exited_unreaped(child.id())?, false))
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
    /// Never our own process.
    fn signal_pid(pid: u32, signal: libc::c_int) {
        if let Some(pid) = to_pid(pid).filter(|_| pid != std::process::id()) {
            // SAFETY: kill takes plain integers and has no memory effects.
            let _ = unsafe { libc::kill(pid, signal) };
        }
    }

    /// A group with nothing left in it but the unreaped leader may answer
    /// ESRCH (or EPERM on macOS); either way there is nothing more to end.
    /// Never group 1 (init's) nor our own group.
    fn signal_group(pgid: u32, signal: libc::c_int) {
        // SAFETY: getpgrp takes no arguments and has no memory effects.
        let own = unsafe { libc::getpgrp() };
        if let Some(pgid) = to_pid(pgid).filter(|&p| p > 1 && p != own) {
            // SAFETY: killpg takes plain integers and has no memory effects.
            let _ = unsafe { libc::killpg(pgid, signal) };
        }
    }

    /// `tty_nr` and `starttime` (fields 7 and 22) of `pid`'s stat line.
    #[cfg(target_os = "linux")]
    fn read_stat(pid: u32) -> Option<(u32, u64)> {
        parse_stat(&std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?)
    }

    /// Fields after the command name, which is in parentheses and may itself
    /// contain spaces and parentheses: `tty_nr` is the fifth, `starttime`
    /// the twentieth.
    #[cfg(target_os = "linux")]
    fn parse_stat(stat: &str) -> Option<(u32, u64)> {
        let rest = &stat[stat.rfind(')')? + 1..];
        let fields: Vec<&str> = rest.split_whitespace().collect();
        let tty_nr: i64 = fields.get(4)?.parse().ok()?;
        let start: u64 = fields.get(19)?.parse().ok()?;
        Some((u32::try_from(tty_nr).ok()?, start))
    }

    #[cfg(target_os = "linux")]
    pub fn terminal_of(pid: u32) -> Option<String> {
        checked_name(read_stat(pid)?.0)
    }

    #[cfg(target_os = "linux")]
    fn checked_name(tty_nr: u32) -> Option<String> {
        let name = terminal_name(tty_nr)?;
        valid_terminal_name(&name).then_some(name)
    }

    /// A process's start time (clock ticks after boot): a pid reused by a
    /// new process gets a different one.
    #[cfg(target_os = "linux")]
    fn identity(pid: u32) -> Option<u64> {
        read_stat(pid).map(|(_, start)| start)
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
        jobs_on_terminal(tty).into_iter().map(|j| j.pid).collect()
    }

    /// Each process on `tty` with its start time, from one read of its stat.
    #[cfg(target_os = "linux")]
    fn jobs_on_terminal(tty: &str) -> Vec<Job> {
        let Ok(entries) = std::fs::read_dir("/proc") else {
            return Vec::new();
        };
        entries
            .filter_map(|e| e.ok()?.file_name().to_str()?.parse::<u32>().ok())
            .filter_map(|pid| {
                let (tty_nr, start) = read_stat(pid)?;
                (checked_name(tty_nr).as_deref() == Some(tty)).then_some(Job {
                    pid,
                    identity: start,
                })
            })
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

    /// Without `/proc`, only whether the pid exists: a reused pid is not
    /// told apart here (as before; `ps -o lstart` could, at a spawn per check).
    #[cfg(not(target_os = "linux"))]
    fn identity(pid: u32) -> Option<u64> {
        is_alive(pid).then_some(0)
    }

    #[cfg(not(target_os = "linux"))]
    fn jobs_on_terminal(tty: &str) -> Vec<Job> {
        processes_on_terminal(tty)
            .into_iter()
            .map(|pid| Job { pid, identity: 0 })
            .collect()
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

    #[cfg(test)]
    mod group_tests {
        use super::*;

        /// A `sleep 60` leading its own group, killed and reaped on drop.
        struct Leader(std::process::Child);

        impl Leader {
            fn spawn() -> Leader {
                let mut command = Command::new("sleep");
                command.arg("60");
                new_group(&mut command);
                Leader(command.spawn().unwrap())
            }
        }

        impl Drop for Leader {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }

        fn recorded(group_allowed: bool) -> (u32, Vec<Target>) {
            let leader = Leader::spawn();
            let pid = leader.0.id();
            let tree = Tree::new(pid);
            let mut sent = Vec::new();
            tree.end_with(Duration::ZERO, group_allowed, &mut |t, _| sent.push(t));
            (pid, sent)
        }

        /// The leader still runs and is unreaped, so only the reaped mark can
        /// stop the group being signalled: it stands in for a reaped leader
        /// whose id was reused.
        #[test]
        fn group_never_signalled_once_marked_reaped() {
            let (pid, sent) = recorded(false);
            assert!(!sent.contains(&Target::Group(pid)), "{sent:?}");
        }

        #[test]
        fn unreaped_leader_group_is_signalled() {
            let (pid, sent) = recorded(true);
            assert_eq!(sent, [Target::Group(pid), Target::Group(pid)]);
        }
    }

    #[cfg(all(test, target_os = "linux"))]
    mod tests {
        use super::*;

        #[test]
        fn stat_fields_after_a_command_name_with_spaces_and_parens() {
            let stat = "42 (a b) (c)) S 1 42 42 34820 42 4194560 1 0 0 0 0 0 0 0 20 0 1 0 98765 0";
            assert_eq!(parse_stat(stat), Some((34820, 98765)));
        }

        #[test]
        fn identity_is_stable_for_a_living_process() {
            let me = std::process::id();
            assert!(identity(me).is_some());
            assert_eq!(identity(me), identity(me));
            assert_eq!(identity(0), None);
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

        pub fn end(&self, _grace: Duration, _group_allowed: bool) {}
    }

    pub fn new_group(_command: &mut Command) {}

    /// `try_wait` reaps what it finds exited.
    pub fn has_exited(child: &mut Child) -> io::Result<(bool, bool)> {
        let exited = child.try_wait()?.is_some();
        Ok((exited, exited))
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
        for bad in ["", "?", "tty", "pts/", "pts/a", "console", "tty/1", "-"] {
            assert!(!valid_terminal_name(bad), "{bad}");
        }
    }
}
