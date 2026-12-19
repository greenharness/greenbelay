//! The deadline a held run is waited with: a test that holds a lock from a
//! second process and expects the run to give up fails, instead of hanging,
//! if the run never does. Its own module, so only the binaries that wait this
//! way include it (the workspace denies `#[allow]`, so `common` cannot carry
//! a helper some of its includers leave unused).
#![cfg(unix)] // process groups and kill(2)

use std::path::Path;
use std::time::{Duration, Instant};

/// A pipe drain on its own thread, so a held child cannot hang the reader.
type Drain = Option<std::thread::JoinHandle<Vec<u8>>>;

fn drain(pipe: Option<impl std::io::Read + Send + 'static>) -> Drain {
    pipe.map(|mut p| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = p.read_to_end(&mut buf); // best effort: a killed child cuts its pipe short
            buf
        })
    })
}

/// The bytes of `pending` once its thread finished by `by`; `None` while it
/// still runs (a descendant holds the pipe), which leaves the thread behind.
fn join_by(pending: Drain, by: Instant) -> Option<Vec<u8>> {
    let Some(handle) = pending else {
        return Some(Vec::new());
    };
    while !handle.is_finished() && Instant::now() < by {
        std::thread::sleep(Duration::from_millis(20));
    }
    handle
        .is_finished()
        .then(|| handle.join().expect("a pipe drain thread panicked"))
}

/// SIGKILL the process group `child` leads, then the child, and reap it.
fn kill_group(child: &mut std::process::Child) {
    extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    const SIGKILL: i32 = 9;
    // The group outlives a reaped leader only while a member is alive, as
    // when a descendant holds the pipe; a vanished group makes this ESRCH.
    if let Ok(pid) = i32::try_from(child.id()) {
        // SAFETY: kill(2) with a negative pid signals that process group only.
        let _ = unsafe { kill(-pid, SIGKILL) }; // best effort: the group may already be gone
    }
    let _ = child.kill(); // best effort: already dead is fine
    let _ = child.wait(); // reap, so no zombie outlives the test
}

/// Wait for a held run that must end on its own: `child` holds `lock` from a
/// second process and is expected to give up within its lock budget.
///
/// Spawn it with `process_group(0)`, piped stdout and stderr, and write its
/// stdin before the call; this drops stdin. Past `deadline` the whole process
/// group is killed and reaped and the test fails naming `lock`, so a reverted
/// bound fails instead of hanging. After a normal exit the drains get the rest
/// of the deadline, at least 500 ms: a pipe a descendant still holds then
/// fails the test with its own message, never an unbounded join.
pub fn wait_within(
    mut child: std::process::Child,
    deadline: Duration,
    lock: &Path,
) -> std::process::Output {
    let start = Instant::now();
    let end = start + deadline;
    drop(child.stdin.take());
    let out = drain(child.stdout.take());
    let err = drain(child.stderr.take());
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Ok(s),
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(20)),
            Ok(None) => break Err("still running".to_string()),
            Err(e) => break Err(format!("try_wait failed: {e}")),
        }
    };
    let pid = child.id();
    let status = match status {
        Ok(s) => s,
        Err(why) => {
            kill_group(&mut child);
            let said = join_by(err, Instant::now() + Duration::from_millis(500)).map_or_else(
                || "stderr unavailable".to_string(),
                |b| format!("stderr:\n{}", String::from_utf8_lossy(&b)),
            );
            panic!(
                "held run still blocked after {:.1} s ({why})\nlock: {}\nchild pid {pid} killed with its process group\nnext: check lock_ledger still bounds its wait\n{said}",
                start.elapsed().as_secs_f64(),
                lock.display(),
            );
        }
    };
    let drains_end = end.max(Instant::now() + Duration::from_millis(500));
    let stdout = join_by(out, drains_end);
    let stderr = join_by(err, drains_end);
    match (stdout, stderr) {
        (Some(stdout), Some(stderr)) => std::process::Output {
            status,
            stdout,
            stderr,
        },
        _ => {
            kill_group(&mut child);
            panic!(
                "held run exited ({status}) but a descendant still holds its output pipe after {:.1} s\nlock: {}\nprocess group {pid} killed\nstderr unavailable",
                start.elapsed().as_secs_f64(),
                lock.display(),
            );
        }
    }
}
