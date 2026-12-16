//! `held_run::wait_within`, the deadline the held-ledger tests wait with: a
//! run that outlives it fails the test, and leaves no process behind.
#![cfg(unix)]

mod held_run;

use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

extern "C" {
    fn kill(pid: i32, sig: i32) -> i32;
}

/// True once `pid` is gone. A killed descendant is reaped by init, not by
/// us, so it may linger as a zombie for a moment.
fn gone_within(pid: i32, limit: Duration) -> bool {
    let end = Instant::now() + limit;
    loop {
        // SAFETY: signal 0 only checks that the process exists.
        if unsafe { kill(pid, 0) } != 0 {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn panic_text(e: &(dyn std::any::Any + Send)) -> String {
    e.downcast_ref::<String>()
        .cloned()
        .or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .unwrap_or_default()
}

#[test]
fn a_run_past_the_deadline_is_killed_and_fails_naming_the_lock() {
    let child = Command::new("sleep")
        .arg("60.0417") // a marker no other process on the machine uses
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let pid = i32::try_from(child.id()).unwrap();
    let start = Instant::now();
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        held_run::wait_within(
            child,
            Duration::from_secs(1),
            Path::new("/x/outcomes.jsonl.lock"),
        )
    }));
    let said = panic_text(&*caught.expect_err("a run past its deadline fails the test"));
    assert!(start.elapsed() < Duration::from_secs(3), "{said}");
    assert!(said.starts_with("held run still blocked after "), "{said}");
    assert!(said.contains("lock: /x/outcomes.jsonl.lock"), "{said}");
    assert!(said.contains("next: check lock_ledger"), "{said}");
    assert!(
        gone_within(pid, Duration::from_secs(5)),
        "pid {pid} outlived the deadline"
    );
}

#[test]
fn a_pipe_held_by_a_descendant_after_exit_fails_with_its_own_message() {
    let dir = std::env::temp_dir().join(format!("greenbelay-wait-within-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pid_file = dir.join("descendant.pid");
    let child = Command::new("sh")
        .arg("-c")
        .arg(r#"sleep 60.0418 & echo $! > "$1"; exit 0"#)
        .arg("sh")
        .arg(&pid_file)
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let start = Instant::now();
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        held_run::wait_within(
            child,
            Duration::from_secs(1),
            Path::new("/x/outcomes.jsonl.lock"),
        )
    }));
    let said = panic_text(&*caught.expect_err("a held pipe fails the test"));
    assert!(start.elapsed() < Duration::from_secs(3), "{said}");
    assert!(
        said.contains("descendant still holds its output pipe"),
        "{said}"
    );
    assert!(said.contains("lock: /x/outcomes.jsonl.lock"), "{said}");
    assert!(!said.contains("lock_ledger"), "{said}");
    let descendant: i32 = std::fs::read_to_string(&pid_file)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert!(
        gone_within(descendant, Duration::from_secs(5)),
        "descendant {descendant} outlived the test"
    );
    let _ = std::fs::remove_dir_all(&dir); // best effort: a leftover temp dir fails nothing
}

#[test]
fn a_run_that_ends_in_time_returns_its_output() {
    let child = Command::new("sh")
        .arg("-c")
        .arg("echo out; echo err >&2; exit 3")
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let o = held_run::wait_within(child, Duration::from_secs(10), Path::new("/x/lock"));
    assert_eq!(o.status.code(), Some(3));
    assert_eq!(o.stdout, b"out\n");
    assert_eq!(o.stderr, b"err\n");
}
