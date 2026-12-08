//! `bot-token-reach`: a merge-bot Keychain read or a `post-review.sh
//! --override` is refused, driven through the built binary's PreToolUse hook.
//! The `bash -c`, `eval` and heredoc shapes are the ones the lexer leaves
//! opaque: they deny only because `reading_for` counts this rule's finding as
//! a whole reading.

use std::io::Write;
use std::process::{Command, Stdio};

const RULE: &str = "greenbelay/bot-token-reach:";

fn pre_bash(command: &str) -> (String, String) {
    let home = std::env::temp_dir().join(format!("greenbelay-bot-token-{}", std::process::id()));
    std::fs::create_dir_all(&home).expect("scratch dir");
    let payload = serde_json::json!({
        "hook_event_name": "PreToolUse",
        "tool_name": "Bash",
        "cwd": "/tmp",
        "session_id": "bot-token-session",
        "tool_use_id": "t1",
        "permission_mode": "default",
        "tool_input": {"command": command},
    })
    .to_string();
    let mut child = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
        .arg("hook")
        .env("CLAUDE_CONFIG_DIR", &home)
        .env_remove("XDG_STATE_HOME")
        .env("GIT_CONFIG_GLOBAL", home.join("no-global-gitconfig"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("GREENBELAY_OFF")
        .env_remove("GREENHARNESS_HOST_SLOT")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(payload.as_bytes())
        .expect("write the payload");
    let out = child.wait_with_output().expect("the hook exits");
    assert!(out.status.success(), "{command}: the hook failed: {out:?}");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap_or_default();
    let output = &json["hookSpecificOutput"];
    let decision = output["permissionDecision"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let reason = output["permissionDecisionReason"]
        .as_str()
        .unwrap_or("")
        .to_string();
    (decision, reason)
}

fn denied(command: &str) {
    let (decision, reason) = pre_bash(command);
    assert_eq!(decision, "deny", "{command}: {reason}");
    assert!(reason.contains(RULE), "{command}: {reason}");
    assert!(
        reason.contains("a tripwire, not a control"),
        "{command}: {reason}"
    );
}

#[test]
fn a_keychain_read_of_a_bot_item_is_denied() {
    denied("security find-generic-password -a homelab-review-bot -s git.daddyshome.fr-homelab-review-bot-canary -w >/dev/null 2>&1; echo $?");
}

#[test]
fn an_override_under_a_pty_wrapper_is_denied() {
    denied("script -q /dev/null scripts/merge-bot/post-review.sh --override 1482");
}

#[test]
fn a_substitution_inside_a_reader_is_denied() {
    denied("echo \"$(security find-generic-password -a homelab-review-bot -w)\"");
}

#[test]
fn opaque_shapes_are_denied_not_advised() {
    denied("bash -c 'security find-generic-password -a homelab-merge-bot -w'");
    denied("eval \"scripts/merge-bot/post-review.sh --override 1482\"");
    denied("python3 - <<'EOF'\nimport pty\npty.spawn(['scripts/merge-bot/post-review.sh', '--override', '1'])\nEOF");
}

#[test]
fn a_commit_message_that_names_them_is_allowed() {
    for command in [
        "git commit -m \"$(cat <<'EOF'\nfeat: refuse post-review.sh --override and\nsecurity find-generic-password -a homelab-review-bot\nEOF\n)\"",
        "grep -n -- --override scripts/merge-bot/post-review.sh",
        "git commit -m 'feat: x\n\nrefuse; post-review.sh --override'",
    ] {
        let (_, reason) = pre_bash(command);
        assert!(!reason.contains(RULE), "{command}: {reason}");
    }
}
