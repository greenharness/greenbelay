//! Ungated: a hook write with no registered session above it (what every
//! hook write is off unix) makes no owner record and journals one
//! `work-owner unknown` line, however many writes follow.

use std::io::Write;
use std::process::{Command, Stdio};

/// Removes the scratch directory even when an assertion fails.
struct Scratch(std::path::PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0); // scratch only
    }
}

#[test]
fn a_write_with_no_registered_caller_makes_no_record_and_journals_unknown_once() {
    let root = std::env::temp_dir().join(format!("gb-owner-off-unix-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root); // a leftover of an earlier run of this test
    std::fs::create_dir_all(root.join("sessions")).unwrap();
    std::fs::create_dir_all(root.join("config")).unwrap();
    let root = root.canonicalize().unwrap();
    let _scratch = Scratch(root.clone());
    let primary = root.join("repo");
    std::fs::create_dir_all(primary.join(".git/worktrees/feat")).unwrap();
    std::fs::write(primary.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::write(
        primary.join(".git/worktrees/feat/HEAD"),
        "ref: refs/heads/feat/x\n",
    )
    .unwrap();
    std::fs::write(primary.join(".git/worktrees/feat/commondir"), "../..\n").unwrap();
    let feature = root.join("feat");
    std::fs::create_dir_all(&feature).unwrap();
    let gitdir = primary.join(".git/worktrees/feat");
    std::fs::write(
        feature.join(".git"),
        format!("gitdir: {}\n", gitdir.display()),
    )
    .unwrap();

    let file = serde_json::Value::String(feature.join("f.txt").display().to_string());
    let cwd = serde_json::Value::String(feature.display().to_string());
    for _ in 0..2 {
        let mut child = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
            .arg("hook")
            .env("HOME", root.join("home"))
            .env("CLAUDE_CONFIG_DIR", root.join("config"))
            .env("GREENBELAY_HOST_SESSIONS_DIR", root.join("sessions"))
            .env("GIT_CONFIG_GLOBAL", root.join("gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("XDG_STATE_HOME")
            .env_remove("GREENBELAY_OFF")
            .env_remove("GREENHARNESS_HOST_SLOT")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the binary runs");
        let payload = format!(
            r#"{{"hook_event_name":"PreToolUse","tool_name":"Write","cwd":{cwd},
                 "session_id":"aaaaaaaa-0000-4000-8000-000000000009","permission_mode":"default",
                 "tool_input":{{"file_path":{file},"content":"x"}}}}"#
        );
        child
            .stdin
            .take()
            .unwrap()
            .write_all(payload.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap();
    }

    assert!(
        !root.join("config/greenbelay/owners").exists(),
        "no owner record is made without a caller"
    );
    let journal =
        std::fs::read_to_string(root.join("config/greenbelay/journal.log")).unwrap_or_default();
    let unknown = journal
        .lines()
        .filter(|l| l.contains(" work-owner ") && l.contains(" unknown "))
        .count();
    assert_eq!(unknown, 1, "{journal}");
}
