//! One bounded child run, for the review brief's greentopo and gh calls and
//! the features block's greencrag calls: a deadline, capped pipes drained on
//! their own threads, and optionally a process group of the child's own.
//!
//! A child that leads its own group never gets the terminal's SIGINT, so the
//! module also keeps which group is live and, once a command asks for it
//! ([`install_interrupt_handler`]), kills that group before an interrupt ends
//! the process.

#[cfg(unix)]
use std::num::NonZeroU32;
use std::path::Path;
use std::process::{Command, Stdio};
#[cfg(unix)]
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering::SeqCst};

/// How often a live child is asked whether it is done.
const POLL: std::time::Duration = std::time::Duration::from_millis(10);

/// What a bounded run answered: how the child exited and what it printed.
pub(crate) struct RunAnswer {
    pub(crate) status: std::process::ExitStatus,
    pub(crate) stdout: Vec<u8>,
    pub(crate) stderr: String,
}

/// What one bounded child run needs.
pub(crate) struct RunSpec<'a> {
    pub(crate) program: &'a std::ffi::OsStr,
    /// How an error spells the command.
    pub(crate) name: &'a str,
    pub(crate) dir: &'a Path,
    pub(crate) args: &'a [&'a str],
    pub(crate) envs: &'a [(&'a str, &'a str)],
    /// Bytes for the child's stdin (written from their own thread, then
    /// closed); `None` is /dev/null.
    pub(crate) stdin: Option<&'a [u8]>,
    /// The child leads its own process group and the deadline kills the group.
    /// An interrupt handler kills it too and words it as the command's one
    /// such child, and only one group is remembered: such runs never overlap.
    pub(crate) own_group: bool,
    /// Bytes kept of stdout and of stderr; the rest is read and dropped so the
    /// child never blocks on a full pipe.
    pub(crate) stdout_cap: usize,
    pub(crate) stderr_cap: usize,
}

/// Why a bounded run gave no answer. The command line never carries stdin bytes.
#[derive(Debug)]
pub(crate) enum RunError {
    /// The program could not be started.
    Spawn { line: String, error: std::io::Error },
    /// The deadline passed; the child (and its group) was killed.
    Timeout {
        line: String,
        secs: u64,
        kill: String,
    },
    /// Reading, writing or waiting failed.
    Io { line: String, what: String },
}

impl std::fmt::Display for RunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RunError::Spawn { line, error } => write!(f, "`{line}` could not run: {error}"),
            RunError::Timeout { line, secs, kill } => {
                write!(f, "`{line}` timed out after {secs} s (kill: {kill})")
            }
            RunError::Io { line, what } => write!(f, "`{line}` {what}"),
        }
    }
}

pub use interrupt::install_interrupt_handler;

/// What an interrupt and a run tell each other. Three atomics, all `SeqCst`:
/// the signal handler stores the signal before it reads the spawning flag, and
/// a run stores the group and drops the flag before it reads the signal, so at
/// least one of the two sees the other. One window is left: a handler on
/// another thread that read the flag before a spawn began can end the process
/// before that spawn reads the signal.
#[cfg(unix)]
struct Slot {
    // holds-until: one `own_group` run at a time; a slot per run once two can
    // overlap. 0 is no group: a pid is never 0.
    group: AtomicU32,
    // holds-until: a per-spawn handshake (the handler waiting for the
    // spawner) ends it. Until then a handler on another thread that read
    // this as false before a spawn began can end the process before that
    // spawn reads `pending`, leaving the new child alive.
    spawning: AtomicBool,
    pending: AtomicI32,
}

/// What the signal handler is to do.
#[cfg(unix)]
#[derive(Debug, PartialEq, Eq)]
enum OnSignal {
    /// A spawn is under way: the spawner acts.
    LeftToSpawner,
    /// End the process, after killing the live group if there is one.
    Die(Option<NonZeroU32>),
}

#[cfg(unix)]
impl Slot {
    const fn new() -> Self {
        Slot {
            group: AtomicU32::new(0),
            spawning: AtomicBool::new(false),
            pending: AtomicI32::new(0),
        }
    }

    fn before_spawn(&self) {
        self.spawning.store(true, SeqCst);
    }

    /// The child leads `group`. Returns the signal that arrived while it was
    /// being spawned: the caller dies by it.
    fn spawned(&self, group: Option<NonZeroU32>) -> Option<i32> {
        self.group.store(group.map_or(0, NonZeroU32::get), SeqCst);
        self.spawn_ended()
    }

    /// Returns the signal to die by when one arrived during the spawn.
    fn spawn_ended(&self) -> Option<i32> {
        self.spawning.store(false, SeqCst);
        Some(self.pending.load(SeqCst)).filter(|signum| *signum != 0)
    }

    /// From the signal handler.
    fn on_signal(&self, signum: i32) -> OnSignal {
        self.pending.store(signum, SeqCst);
        if self.spawning.load(SeqCst) {
            return OnSignal::LeftToSpawner;
        }
        OnSignal::Die(NonZeroU32::new(self.group.load(SeqCst)))
    }

    fn clear(&self, group: NonZeroU32) {
        let _ = self.group.compare_exchange(group.get(), 0, SeqCst, SeqCst); // another value: the slot moved on
    }
}

#[cfg(unix)]
mod interrupt {
    use super::{OnSignal, Slot};
    use std::ffi::{c_int, c_short, c_void};
    use std::num::NonZeroU32;
    use std::sync::OnceLock;

    /// Runs are sequential, so one slot holds the one live group.
    static SLOT: Slot = Slot::new();
    /// The lines for an interrupt that stopped a child, and one that found none.
    static LINES: OnceLock<(&str, &str)> = OnceLock::new();

    #[repr(C)]
    struct PollFd {
        fd: c_int,
        events: c_short,
        revents: c_short,
    }

    #[cfg(target_os = "linux")]
    type Nfds = std::ffi::c_ulong;
    #[cfg(not(target_os = "linux"))]
    type Nfds = std::ffi::c_uint;

    extern "C" {
        fn signal(signum: c_int, handler: usize) -> usize;
        fn raise(signum: c_int) -> c_int;
        fn poll(fds: *mut PollFd, n: Nfds, timeout: c_int) -> c_int;
        fn write(fd: c_int, buffer: *const c_void, count: usize) -> isize;
        fn _exit(status: c_int) -> !;
    }

    const SIGHUP: c_int = 1;
    const SIGINT: c_int = 2;
    const SIGPIPE: c_int = 13;
    const SIGTERM: c_int = 15;
    const SIG_DFL: usize = 0;
    const SIG_IGN: usize = 1;
    const POLLOUT: c_short = 0x4;
    /// What macOS `poll` answers for some terminal devices.
    const POLLNVAL: c_short = 0x20;
    const STDERR: c_int = 2;

    /// From now on SIGINT, SIGTERM and SIGHUP kill the live child group, write
    /// `stopped` (or `idle` when no group was live) to stderr and end the
    /// process by that signal. A signal inherited as ignored stays ignored
    /// (`nohup`, a background job).
    pub fn install_interrupt_handler(stopped: &'static str, idle: &'static str) {
        let _ = LINES.set((stopped, idle)); // a second install keeps the first lines
        let handler = on_interrupt as extern "C" fn(c_int) as *const () as usize;
        for signum in [SIGINT, SIGTERM, SIGHUP] {
            // SAFETY: `signal` takes two integers; `on_interrupt` is an
            // `extern "C" fn(c_int)` that makes async-signal-safe calls only.
            // Ignoring first leaves no moment where an ignored signal is caught.
            unsafe {
                if signal(signum, SIG_IGN) != SIG_IGN {
                    signal(signum, handler);
                }
            }
        }
    }

    extern "C" fn on_interrupt(signum: c_int) {
        match SLOT.on_signal(signum) {
            OnSignal::LeftToSpawner => {}
            OnSignal::Die(group) => die_by(signum, group),
        }
    }

    /// Kills the live group, says so, and ends the process by `signum`.
    /// Async-signal-safe: no allocation, no lock. Inside the handler the
    /// signal is blocked, so it is delivered as the handler returns.
    fn die_by(signum: c_int, live: Option<NonZeroU32>) {
        if let Some(group) = live {
            greenbelay_guard::git::kill_process_group(group.get());
        }
        let line = LINES.get().map(|(stopped, idle)| match live {
            Some(_) => *stopped,
            None => *idle,
        });
        // SAFETY: `poll` gets one valid `PollFd` and a count of 1; `write`
        // gets the pointer and length of a `&'static str`; the other calls
        // take integers only.
        unsafe {
            // A closed stderr must not change the signal the process dies by.
            signal(SIGPIPE, SIG_IGN);
            if let Some(line) = line {
                let mut ready = PollFd {
                    fd: STDERR,
                    events: POLLOUT,
                    revents: 0,
                };
                // Best effort: a full pipe nobody reads must not stop the death.
                if poll(&mut ready, 1, 0) == 1 && ready.revents & (POLLOUT | POLLNVAL) != 0 {
                    write(STDERR, line.as_ptr().cast(), line.len());
                }
            }
            signal(signum, SIG_DFL);
            if raise(signum) != 0 {
                _exit(128 + signum);
            }
        }
    }

    pub(super) fn before_spawn() {
        SLOT.before_spawn();
    }

    pub(super) fn spawn_failed() {
        if let Some(signum) = SLOT.spawn_ended() {
            die_by(signum, None);
        }
    }

    /// Records the live group until the guard drops.
    pub(super) fn spawned(child: u32) -> LiveGroup {
        let group = NonZeroU32::new(child);
        if let Some(signum) = SLOT.spawned(group) {
            die_by(signum, group);
        }
        LiveGroup(group)
    }

    pub(super) struct LiveGroup(Option<NonZeroU32>);

    impl Drop for LiveGroup {
        fn drop(&mut self) {
            // holds-until: greencrag's group id is reused between the group
            // emptying and this clear, and an interrupt lands there; a
            // pidfd-like handle on the group would end it.
            if let Some(group) = self.0 {
                SLOT.clear(group);
            }
        }
    }
}

/// Windows has no handler: a child gets the console's Ctrl-C itself.
#[cfg(not(unix))]
mod interrupt {
    pub fn install_interrupt_handler(_stopped: &'static str, _idle: &'static str) {}

    pub(super) fn before_spawn() {}

    pub(super) fn spawn_failed() {}

    pub(super) fn spawned(_child: u32) {}
}

/// A pipe drained on its own thread: the first `cap` bytes are kept.
fn drain<R: std::io::Read + Send + 'static>(
    mut pipe: R,
    cap: usize,
) -> std::sync::mpsc::Receiver<std::io::Result<Vec<u8>>> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        let mut chunk = [0u8; 8192];
        let drained = loop {
            match pipe.read(&mut chunk) {
                Ok(0) => break Ok(kept),
                Ok(count) => {
                    let room = cap.saturating_sub(kept.len());
                    kept.extend_from_slice(&chunk[..count.min(room)]);
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => break Err(e),
            }
        };
        let _ = sender.send(drained); // the receiver is gone once the deadline passed
    });
    receiver
}

/// Runs `spec` until `deadline`; `limit` only words the timeout error.
pub(crate) fn run_spec(
    spec: &RunSpec<'_>,
    deadline: std::time::Instant,
    limit: std::time::Duration,
) -> Result<RunAnswer, RunError> {
    use std::io::Write;
    use std::sync::mpsc::RecvTimeoutError;
    let line = format!("{} {}", spec.name, spec.args.join(" "));
    let io = |what: String| RunError::Io {
        line: line.clone(),
        what,
    };
    let mut cmd = Command::new(spec.program);
    cmd.args(spec.args)
        .envs(spec.envs.iter().copied())
        .current_dir(spec.dir)
        .stdin(if spec.stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    if spec.own_group {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    if spec.own_group {
        interrupt::before_spawn();
    }
    let mut child = cmd.spawn().map_err(|error| {
        if spec.own_group {
            interrupt::spawn_failed();
        }
        RunError::Spawn {
            line: line.clone(),
            error,
        }
    })?;
    // Held to the end of the run: a grandchild that still holds a pipe is in
    // the group while the readers drain.
    let _live = spec.own_group.then(|| interrupt::spawned(child.id()));
    let kill = |child: &mut std::process::Child| {
        if spec.own_group {
            greenbelay_guard::git::kill_process_group(child.id());
        }
        child.kill().and_then(|()| child.wait())
    };
    let (Some(out_pipe), Some(err_pipe)) = (child.stdout.take(), child.stderr.take()) else {
        let _ = kill(&mut child); // best effort: the run already failed
        return Err(io("has no stdout or stderr".into()));
    };
    let out_rx = drain(out_pipe, spec.stdout_cap);
    let err_rx = drain(err_pipe, spec.stderr_cap);
    // stdin from its own thread, alongside the drains: a child that stops
    // reading, or writes a lot before it reads, cannot stall this one.
    let in_rx = match (spec.stdin, child.stdin.take()) {
        (Some(bytes), Some(mut pipe)) => {
            let bytes = bytes.to_vec();
            let (sender, receiver) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let written = pipe.write_all(&bytes).and_then(|()| pipe.flush());
                drop(pipe);
                let _ = sender.send(written); // the receiver is gone once the deadline passed
            });
            Some(receiver)
        }
        _ => None,
    };
    let kill_on_timeout = |child: &mut std::process::Child| RunError::Timeout {
        line: line.clone(),
        secs: limit.as_secs(),
        kill: format!("{:?}", kill(child)),
    };
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if std::time::Instant::now() < deadline => {
                std::thread::sleep(POLL);
            }
            Ok(None) => return Err(kill_on_timeout(&mut child)),
            Err(e) => {
                let _ = kill(&mut child); // best effort: the run already failed
                return Err(io(format!("could not be waited on: {e}")));
            }
        }
    };
    // The child is gone; a grandchild may still hold a pipe. Wait for the
    // readers only until the deadline, then kill the group.
    let wait = |rx: &std::sync::mpsc::Receiver<std::io::Result<Vec<u8>>>| match rx
        .recv_timeout(deadline.saturating_duration_since(std::time::Instant::now()))
    {
        Ok(done) => Ok(done),
        Err(RecvTimeoutError::Timeout) => Err(()),
        Err(RecvTimeoutError::Disconnected) => Ok(Err(std::io::Error::other("reader panicked"))),
    };
    let stdout = match wait(&out_rx) {
        Ok(done) => done.map_err(|e| io(format!("output could not be read: {e}")))?,
        Err(()) => return Err(kill_on_timeout(&mut child)),
    };
    let stderr = match wait(&err_rx) {
        // What the child said goes into an error message only; an unreadable stderr says nothing.
        Ok(done) => done
            .map(|said| String::from_utf8_lossy(&said).trim().to_string())
            .unwrap_or_default(),
        Err(()) => return Err(kill_on_timeout(&mut child)),
    };
    if let Some(rx) = &in_rx {
        match rx.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now())) {
            // The child exited without reading all of it: its exit status is the answer.
            Ok(Err(e)) if e.kind() != std::io::ErrorKind::BrokenPipe => {
                return Err(io(format!("stdin could not be written: {e}")));
            }
            Ok(_) | Err(RecvTimeoutError::Disconnected) => {}
            Err(RecvTimeoutError::Timeout) => return Err(kill_on_timeout(&mut child)),
        }
    }
    Ok(RunAnswer {
        status,
        stdout,
        stderr,
    })
}

/// Runs a program with stdin from /dev/null, `envs` added to its environment
/// and `limit` as its deadline, keeping all of stdout and stderr (uncapped).
/// The child stays in this process's group: the runner's signal handler does
/// not end it, but a signal sent to the whole foreground group still reaches
/// it. `name` is how an error spells the command; the caller words the error
/// for its own tool.
pub(crate) fn run_bounded_for(
    program: &std::ffi::OsStr,
    name: &str,
    dir: &Path,
    args: &[&str],
    envs: &[(&str, &str)],
    limit: std::time::Duration,
) -> Result<RunAnswer, RunError> {
    let spec = RunSpec {
        program,
        name,
        dir,
        args,
        envs,
        stdin: None,
        own_group: false,
        stdout_cap: usize::MAX,
        stderr_cap: usize::MAX,
    };
    run_spec(&spec, std::time::Instant::now() + limit, limit)
}

/// True only when no PATH entry holds anything named `name` (with the
/// platform's executable suffixes). A non-executable file, a dangling symlink
/// or a lookup that fails for another reason is a candidate, not absence: the
/// spawn then says what is wrong.
pub(crate) fn no_program_on_path(name: &str) -> bool {
    let mut names = vec![std::ffi::OsString::from(name)];
    if cfg!(windows) {
        let suffixes = std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into());
        names.extend(
            suffixes
                .split(';')
                .filter(|suffix| !suffix.is_empty())
                .map(|suffix| std::ffi::OsString::from(format!("{name}{suffix}"))),
        );
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path).all(|dir| {
        names.iter().all(|name| {
            matches!(
                std::fs::symlink_metadata(dir.join(name)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound
            )
        })
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn group(id: u32) -> NonZeroU32 {
        NonZeroU32::new(id).unwrap()
    }

    #[test]
    fn a_signal_with_no_child_has_no_group_to_kill() {
        assert_eq!(Slot::new().on_signal(2), OnSignal::Die(None));
    }

    #[test]
    fn a_signal_during_a_spawn_is_left_to_the_spawner() {
        let slot = Slot::new();
        slot.before_spawn();
        assert_eq!(slot.on_signal(2), OnSignal::LeftToSpawner);
        assert_eq!(slot.spawned(Some(group(77))), Some(2));
    }

    #[test]
    fn a_signal_during_a_spawn_that_fails_is_still_acted_on() {
        let slot = Slot::new();
        slot.before_spawn();
        assert_eq!(slot.on_signal(15), OnSignal::LeftToSpawner);
        assert_eq!(slot.spawn_ended(), Some(15));
    }

    #[test]
    fn a_live_group_is_named_until_it_is_cleared() {
        let slot = Slot::new();
        slot.before_spawn();
        assert_eq!(slot.spawned(Some(group(77))), None);
        slot.clear(group(5));
        assert_eq!(slot.on_signal(1), OnSignal::Die(Some(group(77))));
        slot.clear(group(77));
        assert_eq!(slot.on_signal(1), OnSignal::Die(None));
    }

    /// Long enough that a loaded host never reaches it.
    const ROOMY: std::time::Duration = std::time::Duration::from_secs(10);

    #[test]
    fn a_bounded_run_answers_what_the_program_printed() {
        let answer = run_bounded_for("echo".as_ref(), "echo", Path::new("."), &["hi"], &[], ROOMY)
            .expect("echo runs");
        assert!(answer.status.success());
        assert_eq!(answer.stdout, b"hi\n");
    }

    #[test]
    fn a_bounded_run_of_a_missing_program_is_a_spawn_error() {
        let why = run_bounded_for(
            "/nonexistent/greenbelay-no-such-program".as_ref(),
            "nope",
            Path::new("."),
            &[],
            &[],
            ROOMY,
        )
        .err()
        .expect("no such program");
        assert!(matches!(why, RunError::Spawn { .. }), "{why:?}");
    }

    // A real wait: the deadline kill of a live child is what is tested, and
    // it has no clock to inject. 200 ms against a 5 s child, 10 s ceiling.
    #[test]
    fn a_bounded_run_past_its_limit_is_a_timeout() {
        let started = std::time::Instant::now();
        let why = run_bounded_for(
            "sleep".as_ref(),
            "sleep",
            Path::new("."),
            &["5"],
            &[],
            std::time::Duration::from_millis(200),
        )
        .err()
        .expect("sleep outlives the limit");
        assert!(matches!(why, RunError::Timeout { .. }), "{why:?}");
        assert!(started.elapsed() < ROOMY);
    }
}
