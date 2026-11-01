//! Ending a child together with everything it started, and asking whether a
//! process is alive and which terminal it is on. No absolute program paths:
//! Linux reads `/proc`, macOS finds `ps` on `PATH`. Windows puts each tree in
//! a Job Object.

use std::io;
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// A spawned child and what it starts. On Unix: the child's process group
/// (the child leads it) and, when the child leads a session with its own
/// terminal (a pseudo-terminal's shell), every process on that terminal,
/// which takes in background jobs that job control moved to groups of their
/// own. On Windows: a Job Object holding the child, which every process it
/// starts joins too, set to `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` so dropping
/// the tree also ends whatever is left in it.
///
/// The owner of the leader's `Child` handle reaps it, and must call
/// [`ProcessTree::mark_reaped`] as soon as that handle reports an exit
/// status (from `wait` or `try_wait`). Once marked, `end` never signals the
/// leader's group again: the kernel may already have given that id to an
/// unrelated process. On Windows the mark changes nothing: the tree reaches
/// its processes through handles (the job's, the leader's), which can never
/// name a reused id, so `end` ends the job whether or not it is marked.
pub struct ProcessTree {
    inner: imp::Tree,
    reaped: AtomicBool,
}

impl ProcessTree {
    /// Spawns `command` as the leader of a new tree (on Unix, a new process
    /// group), so `end` reaches its descendants too. Safe to call holding
    /// `crate::process::spawn_lock`: such a child leads no session, so no
    /// `ps` is run to find its terminal.
    ///
    /// On Windows the child starts suspended, joins a new Job Object and only
    /// then runs, so nothing it starts can escape the job; its creation flags
    /// are set here (`CREATE_SUSPENDED | CREATE_NO_WINDOW`), replacing any
    /// the caller set. If the job cannot be set up, the child is killed
    /// before it ran and the error returned.
    pub fn spawn(command: &mut Command) -> io::Result<(Child, ProcessTree)> {
        let (child, inner) = imp::spawn(command)?;
        let tree = ProcessTree {
            inner,
            reaped: AtomicBool::new(false),
        };
        Ok((child, tree))
    }

    /// The tree of a child that something else spawned as a group or session
    /// leader, such as a pseudo-terminal's shell. Call it while the child is
    /// unreaped, so `pid` is still the child's own.
    ///
    /// On Windows the child joins a new Job Object here, after it started:
    /// a process it started before this call is not in the job (see
    /// `imp::Tree::new`). If the job cannot be set up, `end` ends the
    /// leader alone.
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
    ///
    /// On Windows there is no hang-up to send: the whole job is terminated
    /// at once, then `end` waits up to `grace` for its processes to go.
    pub fn end(&self, grace: Duration) {
        self.inner.end(grace, !self.reaped.load(Ordering::SeqCst))
    }

    /// The pids of the processes now in the tree's Job Object; empty when
    /// it has none or cannot be read. For tests and diagnostics.
    #[cfg(windows)]
    pub fn job_pids(&self) -> Vec<u32> {
        self.inner.job_pids()
    }
}

/// Whether a process with this pid exists (on Unix, `kill(pid, 0)`; an
/// unreaped zombie counts as alive). On Windows, whether it has not exited
/// (`OpenProcess` then a zero-timeout `WaitForSingleObject`); one we may not
/// open counts as alive.
pub fn is_alive(pid: u32) -> bool {
    imp::is_alive(pid)
}

/// The name of `pid`'s controlling terminal: `pts/N` or `ttyN` on Linux
/// (from `tty_nr` in `/proc/<pid>/stat`), `ttysNNN` on macOS (from `ps`).
/// `None` when it has none or cannot be read, and always on Windows, where
/// the tree's Job Object takes in a terminal's processes.
pub fn terminal_of(pid: u32) -> Option<String> {
    imp::terminal_of(pid)
}

/// The pids of the processes whose controlling terminal is `tty` (a name
/// as [`terminal_of`] gives it). Always empty on Windows.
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

    /// Spawns the child as the leader of a new process group.
    pub fn spawn(command: &mut Command) -> io::Result<(Child, Tree)> {
        new_group(command);
        let child = command.spawn()?;
        let tree = Tree::new(child.id());
        Ok((child, tree))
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

/// Job Objects. Every handle is an `OwnedHandle`, so it is closed on drop;
/// closing the job's last handle ends whatever is still in it
/// (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`). The job handle is created
/// non-inheritable, so no child holds it open.
#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::io;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
    use std::os::windows::process::CommandExt;
    use std::process::{Child, Command};
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::{
        ERROR_ACCESS_DENIED, ERROR_MORE_DATA, ERROR_NO_MORE_FILES, HANDLE, INVALID_HANDLE_VALUE,
        WAIT_TIMEOUT,
    };
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectBasicAccountingInformation,
        JobObjectBasicProcessIdList, JobObjectExtendedLimitInformation, QueryInformationJobObject,
        SetInformationJobObject, TerminateJobObject, JOBOBJECT_BASIC_ACCOUNTING_INFORMATION,
        JOBOBJECT_BASIC_PROCESS_ID_LIST, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, OpenThread, ResumeThread, TerminateProcess, WaitForSingleObject,
        CREATE_NO_WINDOW, CREATE_SUSPENDED, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
        PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, THREAD_SUSPEND_RESUME,
    };

    const POLL: Duration = Duration::from_millis(20);

    /// The exit code the tree's processes get when `end` terminates them.
    const ENDED: u32 = 1;

    pub struct Tree {
        /// `None` only for an adopted child whose job could not be set up.
        job: Option<OwnedHandle>,
        /// An adopted leader's own handle, so `end` can still terminate it
        /// without a job. Holding it also keeps its pid from being reused.
        leader: Option<OwnedHandle>,
    }

    fn raw(h: &OwnedHandle) -> HANDLE {
        h.as_raw_handle() as HANDLE
    }

    /// Takes ownership of a handle a Win32 call returned, or the call's
    /// error when it returned null.
    fn owned(h: HANDLE) -> io::Result<OwnedHandle> {
        if h.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `h` is a valid handle just returned to us, owned by nothing else.
        Ok(unsafe { OwnedHandle::from_raw_handle(h as RawHandle) })
    }

    /// A Win32 BOOL result as `io::Result`.
    fn check(ok: i32) -> io::Result<()> {
        if ok == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// A new, unnamed, non-inheritable job that ends its processes when its
    /// last handle closes.
    fn new_job() -> io::Result<OwnedHandle> {
        // SAFETY: null attributes (not inheritable) and a null name are valid.
        let job = owned(unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) })?;
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: `info` is a valid JOBOBJECT_EXTENDED_LIMIT_INFORMATION of the
        // size passed, matching the information class.
        check(unsafe {
            SetInformationJobObject(
                raw(&job),
                JobObjectExtendedLimitInformation,
                (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast::<c_void>(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        })?;
        Ok(job)
    }

    fn assign(job: &OwnedHandle, process: HANDLE) -> io::Result<()> {
        // SAFETY: both handles are valid for the duration of the call.
        check(unsafe { AssignProcessToJobObject(raw(job), process) })
    }

    /// Spawns suspended, assigns to a new job, then resumes the main thread,
    /// so the job holds the child before it can start anything. (A child
    /// assigned after it runs could start grandchildren first, and those
    /// would not be in the job.)
    pub fn spawn(command: &mut Command) -> io::Result<(Child, Tree)> {
        command.creation_flags(CREATE_SUSPENDED | CREATE_NO_WINDOW);
        let mut child = command.spawn()?;
        let started = new_job().and_then(|job| {
            assign(&job, child.as_raw_handle() as HANDLE)?;
            resume_threads(child.id())?;
            Ok(job)
        });
        match started {
            Ok(job) => Ok((
                child,
                Tree {
                    job: Some(job),
                    leader: None,
                },
            )),
            Err(e) => {
                // Still suspended (or held by the job, which closes with it):
                // it never ran anything.
                let _ = child.kill();
                let _ = child.wait();
                Err(e)
            }
        }
    }

    /// Resumes the threads of `pid`, a child of ours created suspended: just
    /// its main thread, as nothing else runs in it before that thread does.
    /// The handle std holds for that thread is not exposed on stable Rust
    /// (`ChildExt::main_thread_handle` is unstable), so the thread is found
    /// in a Toolhelp snapshot. The child is unreaped (its `Child` holds a
    /// handle), so `pid` is still its own.
    fn resume_threads(pid: u32) -> io::Result<()> {
        // SAFETY: plain flags; the result is checked below.
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
        if snapshot == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let snapshot = owned(snapshot)?;
        let mut entry = THREADENTRY32 {
            dwSize: size_of::<THREADENTRY32>() as u32,
            ..Default::default()
        };
        let mut resumed = 0;
        // SAFETY: `snapshot` is valid and `entry` writable with dwSize set.
        let mut walk = check(unsafe { Thread32First(raw(&snapshot), &mut entry) });
        while walk.is_ok() {
            if entry.th32OwnerProcessID == pid {
                // SAFETY: plain values; a null result is an error.
                let thread =
                    owned(unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID) })?;
                // SAFETY: `thread` is valid with THREAD_SUSPEND_RESUME;
                // ResumeThread returns u32::MAX on failure.
                if unsafe { ResumeThread(raw(&thread)) } == u32::MAX {
                    return Err(io::Error::last_os_error());
                }
                resumed += 1;
            }
            // SAFETY: as for Thread32First.
            walk = check(unsafe { Thread32Next(raw(&snapshot), &mut entry) });
        }
        // ERROR_NO_MORE_FILES ends the walk; anything else is a failure.
        if let Err(e) = walk {
            if e.raw_os_error() != Some(ERROR_NO_MORE_FILES as i32) {
                return Err(e);
            }
        }
        if resumed == 0 {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "the new process has no thread to resume",
            ));
        }
        Ok(())
    }

    impl Tree {
        /// Opens the leader and assigns it to a new job. Used for a
        /// pseudo-terminal's shell, which portable-pty spawns (ConPTY) with
        /// no hook to start it suspended: it runs before it is assigned, so
        /// a process it starts in that gap stays outside the job. A shell
        /// reads no input before its terminal is served, which happens only
        /// after this, so usually nothing has started yet (a helper such as
        /// one `wsl.exe` starts on its own can still slip out). Any failure
        /// leaves the tree without a job, and `end` terminates the leader
        /// alone.
        pub fn new(pid: u32) -> Tree {
            let access = PROCESS_SET_QUOTA
                | PROCESS_TERMINATE
                | PROCESS_SYNCHRONIZE
                | PROCESS_QUERY_LIMITED_INFORMATION;
            // SAFETY: OpenProcess takes plain values; a null result is an error.
            let leader = owned(unsafe { OpenProcess(access, 0, pid) }).ok();
            let job = leader.as_ref().and_then(|l| {
                let job = new_job().ok()?;
                assign(&job, raw(l)).ok()?;
                Some(job)
            });
            Tree { job, leader }
        }

        /// The job is ended whether or not the leader was reaped: its handle
        /// cannot reach a reused pid.
        pub fn end(&self, grace: Duration, _group_allowed: bool) {
            let deadline = Instant::now() + grace;
            if let Some(job) = &self.job {
                // SAFETY: `job` is a valid job handle.
                if check(unsafe { TerminateJobObject(raw(job), ENDED) }).is_err() {
                    // Nothing more to do here: closing the job (on drop)
                    // still ends what is left in it.
                    return;
                }
                while active_processes(job).is_some_and(|n| n > 0) && Instant::now() < deadline {
                    std::thread::sleep(POLL);
                }
            } else if let Some(leader) = &self.leader {
                // SAFETY: `leader` is a valid process handle with
                // PROCESS_TERMINATE. Failing means it has already exited.
                let _ = unsafe { TerminateProcess(raw(leader), ENDED) };
                let ms = u32::try_from(grace.as_millis()).unwrap_or(u32::MAX - 1);
                // SAFETY: `leader` has PROCESS_SYNCHRONIZE. A timeout or
                // failure only ends the wait early.
                let _ = unsafe { WaitForSingleObject(raw(leader), ms) };
            }
        }

        pub fn job_pids(&self) -> Vec<u32> {
            self.job.as_ref().map(job_pids).unwrap_or_default()
        }
    }

    /// How many processes are in `job` now; `None` if it cannot be read.
    fn active_processes(job: &OwnedHandle) -> Option<u32> {
        let mut info = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        // SAFETY: `info` is a writable JOBOBJECT_BASIC_ACCOUNTING_INFORMATION
        // of the size passed, matching the information class.
        check(unsafe {
            QueryInformationJobObject(
                raw(job),
                JobObjectBasicAccountingInformation,
                (&mut info as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast::<c_void>(),
                size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                std::ptr::null_mut(),
            )
        })
        .ok()?;
        Some(info.ActiveProcesses)
    }

    /// The pids in `job`, growing the buffer while the list does not fit.
    fn job_pids(job: &OwnedHandle) -> Vec<u32> {
        let header = std::mem::offset_of!(JOBOBJECT_BASIC_PROCESS_ID_LIST, ProcessIdList);
        let mut room = 64usize;
        for _ in 0..4 {
            // usize words, so the buffer is aligned for the struct; the list
            // of pids (usize each) follows the header.
            let words = header.div_ceil(size_of::<usize>()) + room;
            let mut buf = vec![0usize; words];
            let bytes = u32::try_from(words * size_of::<usize>()).unwrap_or(u32::MAX);
            // SAFETY: `buf` is writable, aligned for the struct and `bytes`
            // long, matching the information class.
            let r = check(unsafe {
                QueryInformationJobObject(
                    raw(job),
                    JobObjectBasicProcessIdList,
                    buf.as_mut_ptr().cast::<c_void>(),
                    bytes,
                    std::ptr::null_mut(),
                )
            });
            if let Err(e) = r {
                if e.raw_os_error() == Some(ERROR_MORE_DATA as i32) {
                    room *= 4;
                    continue;
                }
                return Vec::new();
            }
            // SAFETY: the call filled in the header at the start of `buf`.
            let list = unsafe { &*buf.as_ptr().cast::<JOBOBJECT_BASIC_PROCESS_ID_LIST>() };
            let (assigned, listed) = (
                list.NumberOfAssignedProcesses as usize,
                list.NumberOfProcessIdsInList as usize,
            );
            if listed < assigned {
                room = assigned + 16;
                continue;
            }
            let first = header / size_of::<usize>();
            return buf[first..first + listed.min(room)]
                .iter()
                .filter_map(|&p| u32::try_from(p).ok())
                .collect();
        }
        Vec::new()
    }

    /// `try_wait` reaps what it finds exited (on Windows, only reads its
    /// exit code: the handle stays open until the `Child` is dropped).
    pub fn has_exited(child: &mut Child) -> io::Result<(bool, bool)> {
        let exited = child.try_wait()?.is_some();
        Ok((exited, exited))
    }

    /// Not yet signalled: a process object is signalled when it exits, so
    /// an exit code of 259 (`STILL_ACTIVE`) cannot fool this.
    pub fn is_alive(pid: u32) -> bool {
        // SAFETY: OpenProcess takes plain values; a null result is an error.
        let opened = owned(unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) });
        let process = match opened {
            Ok(p) => p,
            // It exists but belongs to someone we may not open.
            Err(e) => return e.raw_os_error() == Some(ERROR_ACCESS_DENIED as i32),
        };
        // SAFETY: `process` is valid with PROCESS_SYNCHRONIZE; a zero
        // timeout only polls.
        unsafe { WaitForSingleObject(raw(&process), 0) == WAIT_TIMEOUT }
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
