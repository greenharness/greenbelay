//! `output-audit --fingerprint`: the recipe is recorded, a changed one is
//! refused with nothing on stdout and nothing written, `--rebaseline`
//! accepts it (ticket t87).

use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Stdio;
use std::process::{Command, Output};

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("gb-oaf-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir); // a fresh directory; absent is fine
        std::fs::create_dir_all(dir.join("transcripts")).unwrap();
        Dir(dir)
    }

    fn run(&self, transcripts: &Path, extra: &[&str]) -> Output {
        self.command(transcripts, extra)
            .output()
            .expect("the binary runs")
    }

    fn command(&self, transcripts: &Path, extra: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_greenbelay"));
        cmd.args([
            "output-audit",
            "--since",
            "2026-12-14T00:00:00Z",
            "--until",
            "2026-12-21T00:00:00Z",
            "--transcripts",
        ])
        .arg(transcripts)
        .args(extra)
        .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
        .env("GIT_CONFIG_GLOBAL", self.0.join("global"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("XDG_STATE_HOME", self.0.join("state"));
        cmd
    }

    /// Runs the command through `sh` with `redirect` (such as `2>&1`)
    /// applied to the binary, so the test sees the streams as a terminal
    /// would.
    #[cfg(unix)]
    fn run_with_redirect(&self, transcripts: &Path, extra: &[&str], redirect: &str) -> Output {
        let cmd = self.command(transcripts, extra);
        let mut sh = Command::new("sh");
        sh.arg("-c")
            .arg(format!(r#"exec "$@" {redirect}"#))
            .arg("sh")
            .arg(cmd.get_program())
            .args(cmd.get_args());
        for (key, value) in cmd.get_envs().filter_map(|(k, v)| v.map(|v| (k, v))) {
            sh.env(key, value);
        }
        sh.output().unwrap()
    }

    fn sidecar(&self) -> PathBuf {
        self.0.join("fp.json")
    }

    fn doc(&self) -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(self.sidecar()).unwrap()).unwrap()
    }
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn baseline_then_run_then_a_changed_recipe_is_refused() {
    let dir = Dir::new("flow");
    let fp = dir.sidecar();
    let fp = fp.to_str().unwrap();
    let transcripts = dir.0.join("transcripts");

    let plain = dir.run(&transcripts, &[]);
    assert_eq!(plain.status.code(), Some(0));

    let first = dir.run(&transcripts, &["--fingerprint", fp]);
    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
    assert!(stderr(&first).contains("baseline written"));
    assert_eq!(first.stdout, plain.stdout, "stdout is as without the flag");

    let second = dir.run(&transcripts, &["--fingerprint", fp]);
    assert!(stderr(&second).contains("recorded run 2"));
    assert_eq!(dir.doc()["runs"].as_array().unwrap().len(), 2);

    // Another build's recipe: edit the stored one and restore its hash.
    let mut doc = dir.doc();
    doc["recipe"]["filters"]["summary_bytes"] = serde_json::json!(100);
    let canonical = greenbelay_guard::output_fingerprint::fingerprint(&doc["recipe"]);
    doc["fingerprint"] = serde_json::json!(canonical);
    std::fs::write(dir.sidecar(), doc.to_string()).unwrap();
    let before = std::fs::read(dir.sidecar()).unwrap();

    let refused = dir.run(&transcripts, &["--fingerprint", fp]);
    assert_eq!(refused.status.code(), Some(3));
    assert!(refused.stdout.is_empty(), "nothing on stdout on a refusal");
    let text = stderr(&refused);
    assert!(text.contains("filters.summary_bytes: 100 -> 200"), "{text}");
    assert!(text.contains("--rebaseline"));
    assert_eq!(std::fs::read(dir.sidecar()).unwrap(), before);

    // The printed command, pasted into a POSIX shell, is accepted.
    #[cfg(unix)]
    {
        let line = text
            .lines()
            .skip_while(|l| !l.starts_with("to accept"))
            .nth(1)
            .expect("the rerun command")
            .trim()
            .replacen("greenbelay", env!("CARGO_BIN_EXE_greenbelay"), 1);
        let pasted = Command::new("sh").arg("-c").arg(&line).output().unwrap();
        assert_eq!(pasted.status.code(), Some(0), "{line}: {}", stderr(&pasted));
        assert!(
            stderr(&pasted).contains("rebaselined"),
            "{}",
            stderr(&pasted)
        );
        assert_eq!(dir.doc()["rebaselines"].as_array().unwrap().len(), 1);
    }

    #[cfg(not(unix))]
    {
        let accepted = dir.run(&transcripts, &["--fingerprint", fp, "--rebaseline"]);
        assert_eq!(accepted.status.code(), Some(0), "{}", stderr(&accepted));
    }

    // Another week on the same build shares the fingerprint.
    let other_week = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
        .args([
            "output-audit",
            "--since",
            "2026-11-02T00:00:00Z",
            "--until",
            "2026-11-09T00:00:00Z",
            "--transcripts",
        ])
        .arg(&transcripts)
        .args(["--fingerprint", fp])
        .output()
        .unwrap();
    assert_eq!(other_week.status.code(), Some(0), "{}", stderr(&other_week));
    assert!(
        stderr(&other_week).contains("recorded run 4"),
        "{}",
        stderr(&other_week)
    );
}

#[test]
fn the_usage_text_fits_80_columns() {
    let out = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
        .args(["output-audit", "--help"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("--fingerprint FILE"));
    for line in text.lines() {
        assert!(line.chars().count() <= 80, "{line}");
    }
}

// The rerun command is a POSIX shell line: its paths are quoted for `sh`.
#[cfg(unix)]
#[test]
fn the_rerun_command_survives_a_path_with_a_space_and_an_apostrophe() {
    let dir = Dir::new("quote");
    let odd = dir.0.join("it's here");
    std::fs::create_dir_all(&odd).unwrap();
    let fp = dir.sidecar();
    let fp = fp.to_str().unwrap();
    assert_eq!(dir.run(&odd, &["--fingerprint", fp]).status.code(), Some(0));
    let mut doc = dir.doc();
    doc["recipe"]["window"] = serde_json::json!("another rule");
    doc["fingerprint"] = serde_json::json!(greenbelay_guard::output_fingerprint::fingerprint(
        &doc["recipe"]
    ));
    std::fs::write(dir.sidecar(), doc.to_string()).unwrap();
    let refused = dir.run(&odd, &["--fingerprint", fp]);
    assert_eq!(refused.status.code(), Some(3));
    let line = stderr(&refused)
        .lines()
        .skip_while(|l| !l.starts_with("to accept"))
        .nth(1)
        .expect("the rerun command")
        .trim()
        .replacen("greenbelay", env!("CARGO_BIN_EXE_greenbelay"), 1);
    let pasted = Command::new("sh").arg("-c").arg(&line).output().unwrap();
    assert_eq!(pasted.status.code(), Some(0), "{line}: {}", stderr(&pasted));
}

#[test]
fn usage_and_sidecar_errors_have_their_own_codes() {
    let dir = Dir::new("errors");
    let transcripts = dir.0.join("transcripts");
    let fp = dir.sidecar();
    let fp = fp.to_str().unwrap();
    for extra in [
        vec!["--rebaseline"],
        vec!["--fingerprint", fp, "--rebaseline=x"],
        vec!["--fingerprint"],
        vec!["--fingerprint", fp, "--fingerprint", "other.json"],
    ] {
        let out = dir.run(&transcripts, &extra);
        assert_eq!(out.status.code(), Some(2), "{extra:?}");
        assert!(out.stdout.is_empty());
        assert!(!dir.sidecar().exists());
    }
    std::fs::write(dir.sidecar(), "not json").unwrap();
    let out = dir.run(&transcripts, &["--fingerprint", fp, "--rebaseline"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let err = stderr(&out);
    use greenbelay_guard::output_fingerprint::shell_quote;
    let remedy = format!(
        "to start a new baseline (this discards the recorded runs): rm {} && greenbelay \
         output-audit --since 2026-12-14T00:00:00Z --until 2026-12-21T00:00:00Z \
         --transcripts {} --fingerprint {}",
        shell_quote(fp),
        shell_quote(&transcripts.to_string_lossy()),
        shell_quote(fp)
    );
    assert!(err.contains(&remedy), "{err}");
}

#[test]
fn json_gains_a_fingerprint_key_only_with_the_flag() {
    let dir = Dir::new("json");
    let transcripts = dir.0.join("transcripts");
    let fp = dir.sidecar();
    let fp = fp.to_str().unwrap();
    let without: serde_json::Value =
        serde_json::from_slice(&dir.run(&transcripts, &["--json"]).stdout).unwrap();
    assert!(without.get("fingerprint").is_none());
    let with: serde_json::Value = serde_json::from_slice(
        &dir.run(&transcripts, &["--json", "--fingerprint", fp])
            .stdout,
    )
    .unwrap();
    assert_eq!(with["fingerprint"]["status"], "baseline");
    assert!(with["fingerprint"]["fingerprint"]
        .as_str()
        .unwrap()
        .starts_with("sha256:"));
}

/// A pipe whose read end is closed before the child starts, so its first
/// write fails with EPIPE (or kills the child, with SIGPIPE at its default).
#[cfg(unix)]
fn closed_pipe() -> Stdio {
    use std::os::fd::{FromRawFd, OwnedFd};
    extern "C" {
        fn pipe(fds: *mut i32) -> i32;
        fn close(fd: i32) -> i32;
    }
    let mut fds = [0i32; 2];
    assert_eq!(unsafe { pipe(fds.as_mut_ptr()) }, 0);
    assert_eq!(unsafe { close(fds[0]) }, 0);
    Stdio::from(unsafe { OwnedFd::from_raw_fd(fds[1]) })
}

#[cfg(unix)]
#[test]
fn a_closed_reader_exits_zero_and_the_run_is_recorded() {
    let dir = Dir::new("pipe");
    let transcripts = dir.0.join("transcripts");
    let fp = dir.sidecar();
    let fp = fp.to_str().unwrap();
    let out = dir
        .command(&transcripts, &["--fingerprint", fp])
        .stdout(closed_pipe())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    // Not killed by SIGPIPE (`code()` would be None), not a panic (101).
    assert_eq!(out.status.code(), Some(0), "{:?}", out.status);
    let err = stderr(&out);
    assert!(err.contains("baseline written"), "{err}");
    assert!(!err.contains("panicked"), "{err}");
    assert_eq!(dir.doc()["runs"].as_array().unwrap().len(), 1);
}

#[cfg(unix)]
#[test]
fn a_closed_stdout_and_stderr_still_exit_zero_and_record_the_run() {
    let dir = Dir::new("pipe-both");
    let transcripts = dir.0.join("transcripts");
    let fp = dir.sidecar();
    let fp = fp.to_str().unwrap();
    let status = dir
        .command(&transcripts, &["--fingerprint", fp])
        .stdout(closed_pipe())
        .stderr(closed_pipe())
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(0), "{status:?}");
    assert_eq!(dir.doc()["runs"].as_array().unwrap().len(), 1);
}

#[cfg(unix)]
#[test]
fn help_into_a_closed_reader_exits_zero() {
    let dir = Dir::new("pipe-help");
    let transcripts = dir.0.join("transcripts");
    let out = dir
        .command(&transcripts, &["--help"])
        .stdout(closed_pipe())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{:?}", out.status);
    assert_eq!(stderr(&out), "");
}

#[cfg(unix)]
#[test]
fn a_closed_stderr_keeps_the_usage_and_refusal_exit_codes() {
    let dir = Dir::new("pipe-codes");
    let transcripts = dir.0.join("transcripts");
    let fp = dir.sidecar();
    let fp = fp.to_str().unwrap();
    let usage = dir
        .command(&transcripts, &["--rebaseline"])
        .stdout(Stdio::null())
        .stderr(closed_pipe())
        .status()
        .unwrap();
    assert_eq!(usage.code(), Some(2), "{usage:?}");

    let first = dir
        .command(&transcripts, &["--fingerprint", fp])
        .output()
        .unwrap();
    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
    let mut doc = dir.doc();
    doc["recipe"]["filters"]["summary_bytes"] = serde_json::json!(100);
    let canonical = greenbelay_guard::output_fingerprint::fingerprint(&doc["recipe"]);
    doc["fingerprint"] = serde_json::json!(canonical);
    std::fs::write(dir.sidecar(), doc.to_string()).unwrap();
    let refused = dir
        .command(&transcripts, &["--fingerprint", fp])
        .stdout(Stdio::null())
        .stderr(closed_pipe())
        .status()
        .unwrap();
    assert_eq!(refused.code(), Some(3), "{refused:?}");
}

#[cfg(target_os = "linux")]
#[test]
fn help_that_cannot_be_written_for_another_reason_exits_1() {
    let dir = Dir::new("full");
    let transcripts = dir.0.join("transcripts");
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let out = dir
        .command(&transcripts, &["--help"])
        .stdout(full)
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("cannot write the help"),
        "{}",
        stderr(&out)
    );
}

#[cfg(unix)]
#[test]
fn an_unwritable_directory_still_prints_the_audit_and_exits_1() {
    use std::os::unix::fs::PermissionsExt;
    let dir = Dir::new("ro");
    let transcripts = dir.0.join("transcripts");
    let locked = dir.0.join("locked");
    std::fs::create_dir(&locked).unwrap();
    let mode = |m| std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(m)).unwrap();
    mode(0o500);
    // Asked before the binary runs: its exit code must not decide the skip.
    let bypassed = std::fs::write(locked.join("probe"), "").is_ok();
    if bypassed {
        mode(0o700);
        return; // running as root: the directory is writable anyway
    }
    let fp = locked.join("fp.json");
    let fp = fp.to_str().unwrap();
    let out = dir.run(&transcripts, &["--fingerprint", fp]);
    let json = dir.run(&transcripts, &["--json", "--fingerprint", fp]);
    mode(0o700);
    assert_eq!(out.status.code(), Some(1));
    assert!(!out.stdout.is_empty(), "the audit is printed");
    assert_eq!(json.status.code(), Some(1));
    let audit: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(audit["fingerprint"]["status"], "write-failed");
    for run in [&out, &json] {
        let text = stderr(run);
        assert!(text.contains("not recorded (cannot write"), "{text}");
    }
}

/// The notice about the sidecar follows the audit it describes: merged
/// into one stream, the audit's last line comes before it (ticket t102).
#[cfg(unix)]
#[test]
fn the_fingerprint_notice_follows_the_audit() {
    let dir = Dir::new("order");
    let fp = dir.sidecar();
    let transcripts = dir.0.join("transcripts");
    let plain = dir.run(&transcripts, &[]);
    let audit = String::from_utf8(plain.stdout).unwrap();
    assert!(!audit.trim().is_empty());

    let merged = dir.run_with_redirect(
        &transcripts,
        &["--fingerprint", fp.to_str().unwrap()],
        "2>&1",
    );
    let merged = String::from_utf8(merged.stdout).unwrap();
    assert!(merged.starts_with(&audit), "audit first: {merged}");
    let tail = &merged[audit.len()..];
    assert!(tail.contains("baseline written"), "{tail}");
    assert_eq!(tail.lines().count(), 1, "{tail}");
}

/// A sidecar that cannot be written: the "audit above is complete" notice
/// is still the last line of the merged stream (ticket t102).
#[cfg(unix)]
#[test]
fn the_write_failed_notice_follows_the_audit() {
    use std::os::unix::fs::PermissionsExt;
    let dir = Dir::new("order-fail");
    let locked = dir.0.join("locked");
    std::fs::create_dir_all(&locked).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
    if std::fs::write(locked.join("probe"), b"").is_ok() {
        return; // running as root: the directory cannot be made unwritable
    }
    let sidecar = locked.join("fp.json");
    let transcripts = dir.0.join("transcripts");
    let out = dir.run_with_redirect(
        &transcripts,
        &["--fingerprint", sidecar.to_str().unwrap()],
        "2>&1",
    );
    assert_eq!(out.status.code(), Some(1));
    let merged = String::from_utf8(out.stdout).unwrap();
    let last = merged.lines().last().unwrap();
    assert!(last.ends_with("the audit above is complete"), "{merged}");
    assert!(
        merged.lines().next().unwrap().starts_with("window "),
        "{merged}"
    );
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// Both the sidecar write and stdout fail: the notice is said, without the
/// false "audit above is complete", then the stdout error, exit 1.
#[cfg(target_os = "linux")]
#[test]
fn a_full_stdout_keeps_the_notice_without_the_complete_claim() {
    let dir = Dir::new("devfull");
    use std::os::unix::fs::PermissionsExt;
    let locked = dir.0.join("locked");
    std::fs::create_dir_all(&locked).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
    if std::fs::write(locked.join("probe"), b"").is_ok() {
        return; // running as root: the directory cannot be made unwritable
    }
    let sidecar = locked.join("fp.json");
    let transcripts = dir.0.join("transcripts");
    let out = dir.run_with_redirect(
        &transcripts,
        &["--fingerprint", sidecar.to_str().unwrap()],
        ">/dev/full",
    );
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("not recorded (cannot write"), "{err}");
    assert!(!err.contains("audit above is complete"), "{err}");
    assert!(err.contains("cannot write the audit"), "{err}");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
}
