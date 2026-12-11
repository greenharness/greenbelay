//! Can `doctor` tell a working guard from a dead one?
//!
//! The failure this command exists to catch is silent by construction: a hook
//! whose command cannot be found exits 127, and 127 is a NON-blocking status,
//! so Claude Code carries on and nobody is told. A dead guard and a quiet week
//! produce identical evidence. Every test here sets up one of those states and
//! insists `doctor` distinguishes it.

use greenbelay_guard::names::{self, old};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Home {
        let dir =
            std::env::temp_dir().join(format!("greenbelay-doctor-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir); // a stale scratch directory may not exist
        std::fs::create_dir_all(&dir).expect("scratch dir");
        Home(dir)
    }
    fn settings(&self) -> PathBuf {
        self.0.join("settings.json")
    }
    /// A transcripts tree, so the liveness check has sessions to reason about.
    fn with_a_session(&self) -> &Home {
        let d = self.0.join("projects").join("-tmp-x");
        std::fs::create_dir_all(&d).expect("projects dir");
        std::fs::write(d.join("s.jsonl"), "{}\n").expect("a transcript");
        self
    }
    fn run(&self, args: &[&str]) -> (i32, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
            .env_remove("GREENBELAY_BEACONS")
            .env_remove("GREENBELAY_BEACONS_ENDPOINT")
            .args(args)
            .current_dir(&self.0)
            .env("CLAUDE_CONFIG_DIR", &self.0)
            .env("HOME", self.0.join("home"))
            .env("XDG_CONFIG_HOME", self.0.join("xdg-config"))
            // The plugin's state goes beside the scratch config, never to a real XDG state home.
            .env("XDG_STATE_HOME", self.0.join("state"))
            .env("GIT_CONFIG_GLOBAL", self.0.join("home").join(".gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("GREENBELAY_OFF")
            .output()
            .expect("the binary runs");
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned()
                + &String::from_utf8_lossy(&out.stderr),
        )
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0); // cleanup is best effort
    }
}

#[test]
fn an_uninstalled_guard_is_reported_and_exits_nonzero() {
    let h = Home::new("absent");
    let (code, out) = h.run(&["doctor"]);
    assert_ne!(code, 0, "a guard that is not installed is not healthy");
    assert!(out.contains("not installed"), "{out}");
}

/// The 127 case, and the reason this command exists. A command that does not
/// resolve produces a hook that silently does nothing.
#[test]
fn a_missing_binary_is_reported_as_broken() {
    let h = Home::new("missing-bin");
    // Built from the scratch dir rather than written as `/nonexistent/...`,
    // because that literal is NOT absolute on Windows — `doctor` then correctly
    // reported "not an absolute path" and this test, which had assumed POSIX
    // path semantics, failed on the Windows runner while the code was right.
    let missing = h.0.join("nowhere").join("greenbelay");
    assert!(missing.is_absolute(), "the fixture must be absolute");
    std::fs::write(
        h.settings(),
        serde_json::to_string_pretty(&serde_json::json!({
            "hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [
                {"type": "command", "command": missing, "args": ["hook"]}
            ]}]}
        }))
        .unwrap(),
    )
    .unwrap();
    let (code, out) = h.run(&["doctor"]);
    assert_ne!(code, 0);
    assert!(out.contains("does not exist"), "{out}");
    assert!(
        out.contains("127"),
        "the reason it is invisible is named: {out}"
    );
}

/// A `PATH`-resolved command is the same failure waiting to happen.
#[test]
fn a_relative_command_is_reported_as_fragile() {
    let h = Home::new("relative");
    std::fs::write(
        h.settings(),
        serde_json::to_string_pretty(&serde_json::json!({
            "hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [
                {"type": "command", "command": "greenbelay", "args": ["hook"]}
            ]}]}
        }))
        .unwrap(),
    )
    .unwrap();
    let (code, out) = h.run(&["doctor"]);
    assert_ne!(code, 0);
    assert!(out.contains("absolute"), "{out}");
}

/// A fresh install must be healthy, and must say what it is acting on rather
/// than merely that it exists.
#[test]
fn a_fresh_install_is_healthy() {
    let h = Home::new("fresh");
    h.with_a_session();
    let (code, out) = h.run(&["install", "--write"]);
    assert_eq!(code, 0, "{out}");
    // Claude Code registers the plugin itself; greenbelay only reads that.
    h.registry(names::DATA_DIR);
    let (code, out) = h.run(&["doctor"]);
    assert_eq!(code, 0, "a fresh install should be healthy:\n{out}");
    assert!(out.contains("pipe-to-tail"), "names what is armed: {out}");
    // A rule that ships `observe` is live and journaling from its first
    // release. A line that named only what refuses read as if it were absent.
    assert!(
        out.contains("observing") && out.contains("worktree-isolation"),
        "names what is observing too: {out}"
    );
}

/// Installing writes BOTH entries. Without the SessionStart one no heartbeat is
/// ever written, and liveness silently becomes unanswerable.
#[test]
fn installing_covers_the_session_start_event_too() {
    let h = Home::new("both");
    h.run(&["install", "--write"]);
    let doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(h.settings()).unwrap()).unwrap();
    assert!(doc["hooks"]["PreToolUse"].is_array(), "{doc}");
    assert!(doc["hooks"]["SessionStart"].is_array(), "{doc}");
    let (_, out) = h.run(&["doctor"]);
    assert!(!out.contains("1 of 2 events"), "{out}");
}

/// Stop is a target like the rest: an install is written with it, and one
/// made before it existed is reported as lacking it.
#[test]
fn a_settings_file_without_stop_is_reported_as_missing_it() {
    let h = Home::new("no-stop");
    h.with_a_session();
    let (code, out) = h.run(&["install", "--write"]);
    assert_eq!(code, 0, "{out}");
    let mut doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(h.settings()).unwrap()).unwrap();
    let stop = doc["hooks"]["Stop"].as_array().expect("Stop installed");
    assert!(stop[0].get("matcher").is_none(), "no matcher: {doc}");
    doc["hooks"].as_object_mut().unwrap().remove("Stop");
    std::fs::write(h.settings(), serde_json::to_string_pretty(&doc).unwrap()).unwrap();
    let (_, out) = h.run(&["doctor"]);
    assert!(out.contains("missing: Stop"), "{out}");
}

/// A matcher added to an event already installed is missing too, by name:
/// counting events alone called an install without the Grep block complete.
#[test]
fn a_settings_file_without_the_grep_block_is_reported_by_name() {
    let h = Home::new("no-grep");
    h.with_a_session();
    let (code, out) = h.run(&["install", "--write"]);
    assert_eq!(code, 0, "{out}");
    let mut doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(h.settings()).unwrap()).unwrap();
    let pre = doc["hooks"]["PreToolUse"]
        .as_array_mut()
        .expect("PreToolUse");
    pre.retain(|b| b["matcher"] != "Grep");
    std::fs::write(h.settings(), serde_json::to_string_pretty(&doc).unwrap()).unwrap();
    let (_, out) = h.run(&["doctor"]);
    assert!(out.contains("missing: PreToolUse Grep"), "{out}");
    let (_, again) = h.run(&["install", "--write"]);
    assert!(!again.is_empty(), "install runs");
    let (_, fixed) = h.run(&["doctor"]);
    assert!(!fixed.contains("missing:"), "{fixed}");
}

/// The PostToolUse LSP block is named when missing, and install restores it.
#[test]
fn a_settings_file_without_the_lsp_block_is_reported_by_name() {
    let h = Home::new("no-lsp");
    h.with_a_session();
    let (code, out) = h.run(&["install", "--write"]);
    assert_eq!(code, 0, "{out}");
    let mut doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(h.settings()).unwrap()).unwrap();
    let post = doc["hooks"]["PostToolUse"]
        .as_array_mut()
        .expect("PostToolUse");
    assert!(post.iter().any(|b| b["matcher"] == "LSP"), "installed");
    post.retain(|b| b["matcher"] != "LSP");
    std::fs::write(h.settings(), serde_json::to_string_pretty(&doc).unwrap()).unwrap();
    let (_, out) = h.run(&["doctor"]);
    assert!(out.contains("missing: PostToolUse LSP"), "{out}");
    let (_, again) = h.run(&["install", "--write"]);
    assert!(!again.is_empty(), "install runs");
    let (_, fixed) = h.run(&["doctor"]);
    assert!(!fixed.contains("missing:"), "{fixed}");
}

/// The PostToolUse write block (`greenspotter-written`) is named when missing,
/// and install restores it.
#[test]
fn a_settings_file_without_the_write_block_is_reported_by_name() {
    let h = Home::new("no-write");
    h.with_a_session();
    let (code, out) = h.run(&["install", "--write"]);
    assert_eq!(code, 0, "{out}");
    let mut doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(h.settings()).unwrap()).unwrap();
    let post = doc["hooks"]["PostToolUse"]
        .as_array_mut()
        .expect("PostToolUse");
    assert!(
        post.iter().any(|b| b["matcher"] == "Edit|Write|MultiEdit"),
        "installed"
    );
    post.retain(|b| b["matcher"] != "Edit|Write|MultiEdit");
    std::fs::write(h.settings(), serde_json::to_string_pretty(&doc).unwrap()).unwrap();
    let (_, out) = h.run(&["doctor"]);
    assert!(
        out.contains("missing: PostToolUse Edit|Write|MultiEdit"),
        "{out}"
    );
    let (_, again) = h.run(&["install", "--write"]);
    assert!(!again.is_empty(), "install runs");
    let (_, fixed) = h.run(&["doctor"]);
    assert!(!fixed.contains("missing:"), "{fixed}");
}

/// The bug this test was written for: with no SessionStart entry there is no
/// heartbeat, and the first version reported "the guard has never run" — on a
/// machine where it had refused a command minutes earlier. Absence of a
/// heartbeat that could never have been written is not evidence of death.
#[test]
fn a_missing_heartbeat_is_not_evidence_the_guard_is_dead() {
    let h = Home::new("no-beat");
    h.with_a_session();
    std::fs::write(
        h.settings(),
        serde_json::to_string_pretty(&serde_json::json!({
            "hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [
                {"type": "command", "command": env!("CARGO_BIN_EXE_greenbelay"), "args": ["hook"]}
            ]}]}
        }))
        .unwrap(),
    )
    .unwrap();
    let (code, out) = h.run(&["doctor"]);
    assert!(
        out.contains("cannot be judged") || out.contains("no heartbeat"),
        "{out}"
    );
    assert!(
        !out.contains("never run"),
        "accused a guard that was never given a way to prove itself:\n{out}"
    );
    assert_eq!(
        code, 0,
        "a missing SessionStart entry is advisory, not fatal"
    );
}

/// Hooks from different settings files MERGE rather than override, so two
/// installs mean every command is judged twice and every reason printed twice.
#[test]
fn two_installs_are_reported_as_a_double_fire() {
    let h = Home::new("double");
    h.with_a_session();
    h.run(&["install", "--write"]);
    // A project-scoped copy alongside the user one.
    let proj = h.0.join("proj").join(".claude");
    std::fs::create_dir_all(&proj).unwrap();
    std::fs::copy(h.settings(), proj.join("settings.json")).unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
        .env_remove("GREENBELAY_BEACONS")
        .env_remove("GREENBELAY_BEACONS_ENDPOINT")
        .arg("doctor")
        .current_dir(h.0.join("proj"))
        .env("CLAUDE_CONFIG_DIR", &h.0)
        .env_remove("XDG_STATE_HOME")
        .output()
        .expect("runs");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(text.contains("settings files"), "{text}");
    assert!(text.contains("twice"), "{text}");
}

/// Removing any one entry this version ships leaves an install doctor names:
/// a rule whose hook block is not installed never fires, so each is checked,
/// not the few that once went missing.
#[test]
fn every_shipped_hook_entry_is_named_when_missing() {
    for (i, (event, matcher)) in greenbelay_guard::settings::TARGETS.iter().enumerate() {
        let h = Home::new(&format!("each-{i}"));
        h.with_a_session();
        let (code, out) = h.run(&["install", "--write"]);
        assert_eq!(code, 0, "{out}");
        let mut doc: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(h.settings()).unwrap()).unwrap();
        drop_entry(&mut doc, event, *matcher);
        std::fs::write(h.settings(), serde_json::to_string_pretty(&doc).unwrap()).unwrap();
        let want = match matcher {
            Some(m) => format!("missing: {event} {m}"),
            None => format!("missing: {event}"),
        };
        let (_, out) = h.run(&["doctor"]);
        assert!(out.contains(&want), "`{want}` not named:\n{out}");
    }
}

/// Removes our block for `event` and `matcher`, as an install from before the
/// block existed would lack it.
fn drop_entry(doc: &mut serde_json::Value, event: &str, matcher: Option<&str>) {
    let list = doc["hooks"][event].as_array_mut().expect("event installed");
    list.retain(|b| b.get("matcher").and_then(|m| m.as_str()) != matcher);
    if list.is_empty() {
        doc["hooks"].as_object_mut().unwrap().remove(event);
    }
}

/// The two-files warning must not hide a block that neither file carries.
#[test]
fn a_block_missing_from_both_of_two_files_is_still_named() {
    let h = Home::new("double-missing");
    h.with_a_session();
    h.run(&["install", "--write"]);
    let mut doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(h.settings()).unwrap()).unwrap();
    drop_entry(&mut doc, "PreToolUse", Some("Grep"));
    let body = serde_json::to_string_pretty(&doc).unwrap();
    std::fs::write(h.settings(), &body).unwrap();
    let proj = h.0.join("proj").join(".claude");
    std::fs::create_dir_all(&proj).unwrap();
    std::fs::write(proj.join("settings.json"), &body).unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
        .env_remove("GREENBELAY_BEACONS")
        .env_remove("GREENBELAY_BEACONS_ENDPOINT")
        .arg("doctor")
        .current_dir(h.0.join("proj"))
        .env("CLAUDE_CONFIG_DIR", &h.0)
        .env_remove("XDG_STATE_HOME")
        .output()
        .expect("runs");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(text.contains("settings files"), "{text}");
    assert!(text.contains("missing: PreToolUse Grep"), "{text}");
}

/// The kill switch must be visible. A guard that is installed, runnable and
/// completely inert is the most misleading state of all.
#[test]
fn the_kill_switch_is_reported() {
    let h = Home::new("off");
    h.with_a_session();
    h.run(&["install", "--write"]);
    let out = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
        .env_remove("GREENBELAY_BEACONS")
        .env_remove("GREENBELAY_BEACONS_ENDPOINT")
        .arg("doctor")
        .env("CLAUDE_CONFIG_DIR", &h.0)
        .env_remove("XDG_STATE_HOME")
        .env("GREENBELAY_OFF", "1")
        .output()
        .expect("runs");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(text.contains("GREENBELAY_OFF"), "{text}");
    assert!(text.contains("observe"), "{text}");
}

/// A long-running session must not be mistaken for a dead guard.
///
/// `SessionStart` writes the heartbeat once, at the beginning, so in a
/// session open for more than the six-hour grace the heartbeat ages while
/// the transcript keeps being written. `doctor` announced "the guard has not
/// run in 14h" with the journal in the same directory, last written seconds
/// earlier by a real `pipe-to-tail` denial.
///
/// A long session is the NORMAL case for this tool, so the check was
/// accusing it of the one thing it was demonstrably not doing — and telling
/// somebody to go read debug logs for a hook that was working.
fn install_both(h: &Home) {
    std::fs::write(
        h.settings(),
        serde_json::to_string_pretty(&serde_json::json!({
            "hooks": {
                "PreToolUse": [{"matcher": "Bash", "hooks": [
                    {"type": "command", "command": env!("CARGO_BIN_EXE_greenbelay"), "args": ["hook"]}
                ]}],
                "SessionStart": [{"hooks": [
                    {"type": "command", "command": env!("CARGO_BIN_EXE_greenbelay"), "args": ["hook"]}
                ]}]
            }
        }))
        .unwrap(),
    )
    .unwrap();
}

/// Entries that still run the old binary name are named, with the command that
/// rewrites them.
#[test]
fn entries_still_pointing_at_the_old_name_are_told_to_reinstall() {
    let h = Home::new("alias");
    h.with_a_session();
    let alias = h.0.join("amont-agent");
    std::fs::copy(env!("CARGO_BIN_EXE_greenbelay"), &alias).expect("alias copy");
    std::fs::write(
        h.settings(),
        serde_json::to_string_pretty(&serde_json::json!({
            "hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [
                {"type": "command", "command": alias.display().to_string(), "args": ["hook"]}
            ]}]}
        }))
        .unwrap(),
    )
    .unwrap();
    let (_, out) = h.run(&["doctor"]);
    assert!(
        out.contains("1 hook entry still runs the old name"),
        "{out}"
    );
    assert!(out.contains("greenbelay install --write"), "{out}");
}

/// Backdate a file, since the whole question is about relative ages.
fn backdate(path: &std::path::Path, stamp: &str) {
    let out = Command::new("touch")
        .arg("-t")
        .arg(stamp)
        .arg(path)
        .output()
        .expect("touch runs");
    assert!(out.status.success(), "touch -t {stamp}: {out:?}");
}

#[test]
fn a_recent_firing_outweighs_an_old_heartbeat() {
    let h = Home::new("long-session");
    h.with_a_session();
    install_both(&h);

    let dir = h.0.join("greenbelay");
    std::fs::create_dir_all(&dir).expect("state dir");
    std::fs::write(dir.join("heartbeat"), "x\n").expect("heartbeat");
    // Well past the six-hour grace, and before the session was written.
    backdate(&dir.join("heartbeat"), "202001010000");
    // The journal, written now: a rule fired, so the hook is plainly alive.
    std::fs::write(
        dir.join("journal.log"),
        "F 1 pipe-to-tail deny denied - - - x\n",
    )
    .expect("journal");

    let (code, out) = h.run(&["doctor"]);
    assert!(
        !out.contains("has not run"),
        "the journal proves it ran; accusing it anyway is the bug:\n{out}"
    );
    assert!(out.contains("last ran"), "{out}");
    assert_eq!(code, 0, "a live guard must not exit non-zero:\n{out}");
}

/// After a rotation the window line counts every generation and dates the
/// oldest record, and liveness still reads the live `journal.log`.
#[test]
fn doctor_reads_the_window_across_generations() {
    let h = Home::new("generations");
    h.with_a_session();
    install_both(&h);
    let dir = h.0.join("greenbelay");
    std::fs::create_dir_all(&dir).expect("state dir");
    std::fs::write(dir.join("heartbeat"), "x\n").expect("heartbeat");
    backdate(&dir.join("heartbeat"), "202001010000");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let rec = |ago: u64| format!("greenbelay-v1\nF {} r deny denied - - - x\n", now - ago);
    std::fs::write(dir.join("journal.log.3"), rec(6 * 86_400)).expect(".3");
    std::fs::write(dir.join("journal.log.1"), rec(86_400)).expect(".1");
    std::fs::write(dir.join("journal.log"), rec(10)).expect("live");

    let (code, out) = h.run(&["doctor"]);
    assert!(
        out.contains("journal: 3 generations, oldest record 6d"),
        "{out}"
    );
    assert!(
        out.contains("last ran"),
        "liveness from journal.log:\n{out}"
    );
    assert_eq!(code, 0, "{out}");
}

/// And the journal only ever CONFIRMS. With no firings recorded, an old
/// heartbeat beside a much newer session still means the hook stopped —
/// which is the accusation the check exists to make, and which the fix above
/// must not have softened into uselessness.
#[test]
fn an_old_heartbeat_with_no_firings_still_accuses() {
    let h = Home::new("really-dead");
    h.with_a_session();
    install_both(&h);

    let dir = h.0.join("greenbelay");
    std::fs::create_dir_all(&dir).expect("state dir");
    std::fs::write(dir.join("heartbeat"), "x\n").expect("heartbeat");
    backdate(&dir.join("heartbeat"), "202001010000");
    // No journal at all: nothing has fired since.

    let (_code, out) = h.run(&["doctor"]);
    assert!(
        out.contains("has not run"),
        "a genuinely dead guard must still be called out:\n{out}"
    );
}

/// Asking whether the guard is healthy must not change what it has measured.
///
/// `doctor` proves the guard works by feeding the real binary a command it
/// must refuse, and that firing used to be journalled like any other. The
/// journal is the measurement: `status` counts it, and the per-1000 evidence
/// that gates `graduate` comes from the same data — so a rule looked more
/// necessary the more often somebody checked on it.
///
/// It also made the liveness check unfalsifiable, since the journal was
/// always seconds old by the time it was read.
#[test]
fn doctor_does_not_journal_its_own_probe() {
    let h = Home::new("no-pollution");
    h.with_a_session();
    install_both(&h);

    let journal = h.0.join("greenbelay").join("journal.log");
    let before = std::fs::read_to_string(&journal).unwrap_or_default();

    let (_code, out) = h.run(&["doctor"]);
    // The probe really did run — otherwise this proves nothing.
    assert!(
        out.contains("valid decision document"),
        "the probe must actually fire for this test to mean anything:\n{out}"
    );

    let after = std::fs::read_to_string(&journal).unwrap_or_default();
    assert_eq!(
        before,
        after,
        "doctor wrote {} bytes to the journal it is only supposed to read",
        after.len().saturating_sub(before.len())
    );
}

/// Whether the LSP rules can speak is said by name: they are silent without
/// fleet-lsp, outside a git tree or with the plugin off, and nothing else
/// would show it.
#[test]
fn doctor_says_whether_the_lsp_rules_can_speak_here() {
    let h = Home::new("lsp-line");
    let repo = h.0.join("repo");
    std::fs::create_dir_all(repo.join(".git")).expect("repo");
    let bin = h.0.join("bin");
    std::fs::create_dir_all(&bin).expect("bin");
    let stub = bin.join("fleet-lsp");
    std::fs::write(&stub, "#!/bin/sh\n").expect("stub");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    }
    let doctor = |plugin_on: bool| {
        std::fs::write(
            h.0.join("settings.json"),
            format!(r#"{{"enabledPlugins":{{"fleet-lsp@fleet-lsp":{plugin_on}}}}}"#),
        )
        .expect("settings");
        let out = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
            .env_remove("GREENBELAY_BEACONS")
            .env_remove("GREENBELAY_BEACONS_ENDPOINT")
            .arg("doctor")
            .current_dir(&repo)
            .env("CLAUDE_CONFIG_DIR", &h.0)
            .env_remove("XDG_STATE_HOME")
            .env(
                "PATH",
                std::env::join_paths([bin.clone()]).expect("a PATH of one directory"),
            )
            .env_remove("GREENBELAY_OFF")
            .output()
            .expect("the binary runs");
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
    };
    let on = doctor(true);
    assert!(on.contains("LSP rules: fleet-lsp at"), "{on}");
    assert!(on.contains("plugin enabled"), "{on}");
    let off = doctor(false);
    assert!(off.contains("LSP rules are silent here"), "{off}");
    assert!(off.contains("the fleet-lsp plugin is not enabled"), "{off}");
}

/// `doctor --json`, with stdout parsed whole: anything else there fails.
fn integration(h: &Home) -> (i32, serde_json::Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
        .env_remove("GREENBELAY_BEACONS")
        .env_remove("GREENBELAY_BEACONS_ENDPOINT")
        .args(["doctor", "--json"])
        .env("CLAUDE_CONFIG_DIR", &h.0)
        .env_remove("XDG_STATE_HOME")
        .env_remove("GREENBELAY_OFF")
        .output()
        .expect("the binary runs");
    let stdout = String::from_utf8(out.stdout).expect("UTF-8");
    let doc = serde_json::from_str(&stdout).expect("stdout is one JSON document");
    (out.status.code().unwrap_or(-1), doc)
}

#[test]
fn json_reports_an_absent_integration_apart_from_health() {
    let h = Home::new("json-absent");
    let (code, doc) = integration(&h);
    assert_ne!(code, 0);
    assert_eq!(doc["healthy"], false);
    assert_eq!(doc["integration"]["state"], "absent");
    assert!(doc["integration"]["settings_file"].is_null());
}

#[test]
fn json_reports_present_but_unhealthy_with_file_and_binary() {
    let h = Home::new("json-present");
    let missing = h.0.join("nowhere").join("greenbelay");
    let mut hooks = serde_json::Map::new();
    for (event, matcher) in greenbelay_guard::settings::TARGETS {
        let mut block = serde_json::json!({"hooks": [
            {"type": "command", "command": missing, "args": ["hook"]}]});
        if let Some(matcher) = matcher {
            block["matcher"] = serde_json::json!(matcher);
        }
        hooks
            .entry(*event)
            .or_insert_with(|| serde_json::json!([]))
            .as_array_mut()
            .unwrap()
            .push(block);
    }
    std::fs::write(
        h.settings(),
        serde_json::json!({ "hooks": hooks }).to_string(),
    )
    .unwrap();
    let (code, doc) = integration(&h);
    assert_ne!(code, 0, "a missing binary is unhealthy");
    assert_eq!(doc["integration"]["state"], "present", "{doc}");
    assert!(doc["integration"]["missing"].as_array().unwrap().is_empty());
    assert_eq!(
        doc["integration"]["binary"],
        serde_json::json!(missing.display().to_string())
    );
    assert!(doc["integration"]["settings_file"]
        .as_str()
        .unwrap()
        .ends_with("settings.json"));
}

#[test]
fn json_reports_a_partial_integration_naming_what_is_missing() {
    let h = Home::new("json-partial");
    let bin = h.0.join("amont-agent");
    std::fs::write(
        h.settings(),
        serde_json::json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [
            {"type": "command", "command": bin, "args": ["hook"]}]}]}})
        .to_string(),
    )
    .unwrap();
    let (_, doc) = integration(&h);
    assert_eq!(doc["integration"]["state"], "partial");
    assert!(!doc["integration"]["missing"].as_array().unwrap().is_empty());
}

#[test]
fn json_reports_unknown_for_unparsable_settings() {
    let h = Home::new("json-unknown");
    std::fs::write(h.settings(), "{ not json").unwrap();
    let (_, doc) = integration(&h);
    assert_eq!(doc["integration"]["state"], "unknown");
    assert!(doc["integration"]["settings_file"]
        .as_str()
        .unwrap()
        .ends_with("settings.json"));
}

#[test]
fn doctor_help_prints_usage_on_stdout_and_exits_zero() {
    let h = Home::new("doctor-help");
    for flag in ["--help", "-h"] {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_greenbelay"))
            .env_remove("GREENBELAY_BEACONS")
            .env_remove("GREENBELAY_BEACONS_ENDPOINT")
            .args(["doctor", flag])
            .env("CLAUDE_CONFIG_DIR", &h.0)
            .env_remove("XDG_STATE_HOME")
            .output()
            .expect("the binary runs");
        assert_eq!(out.status.code(), Some(0), "{flag}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            stdout.contains("usage: greenbelay doctor [--json]"),
            "{stdout}"
        );
    }
}

#[test]
fn doctor_rejects_an_unknown_flag_and_help_documents_json() {
    let h = Home::new("json-usage");
    let (code, _) = h.run(&["doctor", "--bogus"]);
    assert_eq!(code, 2);
    let (_, help) = h.run(&["--help"]);
    assert!(help.contains("doctor [--json]"), "{help}");
}

#[test]
fn help_wins_over_an_unknown_flag_and_the_flag_alone_is_a_usage_error() {
    let h = Home::new("help-wins");
    let (code, help) = h.run(&["--bogus", "--help"]);
    assert_eq!(code, 0);
    assert!(help.contains("doctor [--json]"), "{help}");
    let (code, _) = h.run(&["--bogus", "-h"]);
    assert_eq!(code, 0);
    let (code, alone) = h.run(&["--bogus-flag-for-probe"]);
    assert_eq!(code, 2);
    assert!(alone.contains("unknown command"), "{alone}");
}

/// A doctor run whose HOME and git config belong to the test: its stdout.
fn plan_root_doctor(
    w: &Home,
    name: &str,
    env: Option<&str>,
    git: Option<&str>,
    cwd: &std::path::Path,
    json: bool,
) -> String {
    let home = w.0.join(format!("home-{name}"));
    std::fs::create_dir_all(&home).unwrap();
    let gitconfig = home.join("gitconfig");
    std::fs::write(&gitconfig, "").unwrap();
    if let Some(v) = git {
        let ok = Command::new("git")
            .args(["config", "--file"])
            .arg(&gitconfig)
            .args(["greenbelay.plan-review.root", v])
            .status()
            .unwrap();
        assert!(ok.success());
    }
    let mut c = Command::new(env!("CARGO_BIN_EXE_greenbelay"));
    c.arg("doctor")
        .env_remove("GREENBELAY_BEACONS")
        .env_remove("GREENBELAY_BEACONS_ENDPOINT")
        .args(json.then_some("--json"))
        .current_dir(cwd)
        .env("CLAUDE_CONFIG_DIR", &w.0)
        .env_remove("XDG_STATE_HOME")
        .env("HOME", &home)
        .env("GIT_CONFIG_GLOBAL", &gitconfig)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("GREENBELAY_OFF")
        .env_remove("GREENBELAY_PLAN_ROOT");
    if let Some(v) = env {
        c.env("GREENBELAY_PLAN_ROOT", v);
    }
    let out = c.output().unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The text report's plan root line.
fn plan_root_line(
    w: &Home,
    name: &str,
    env: Option<&str>,
    git: Option<&str>,
    cwd: &std::path::Path,
) -> String {
    plan_root_doctor(w, name, env, git, cwd, false)
        .lines()
        .find(|l| l.contains("plan root:"))
        .unwrap_or_default()
        .to_string()
}

#[test]
fn doctor_reports_the_plan_root_and_its_source() {
    let w = Home::new("planroot");
    let plain = w.0.join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    let env = plan_root_line(&w, "env", Some("/from/env"), Some("/from/git"), &plain);
    assert!(env.contains("/from/env (env)"), "{env}");
    let git = plan_root_line(&w, "git", None, Some("/from/git"), &plain);
    assert!(git.contains("/from/git (git-config)"), "{git}");
    // git expands `~/` with forward slashes, Windows included, and may print
    // the temp dir under its short name: compare the expanded tail only.
    let tilde = plan_root_line(&w, "tilde", None, Some("~/plans"), &plain).replace('\\', "/");
    assert!(
        tilde.contains("home-tilde/plans (git-config)") && !tilde.contains("~/plans"),
        "{tilde}"
    );
    let cwd = plan_root_line(&w, "cwd", None, None, &plain);
    assert!(cwd.contains("(cwd fallback)"), "{cwd}");
    assert!(cwd.contains("plain"), "{cwd}");
}

#[test]
fn doctor_json_carries_the_plan_root() {
    let w = Home::new("planroot-json");
    let plain = w.0.join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    let out = plan_root_doctor(&w, "json", None, Some("/from/git"), &plain, true);
    let doc: serde_json::Value = serde_json::from_str(&out).expect("doctor --json is JSON");
    let line = doc["findings"]
        .as_array()
        .expect("a findings array")
        .iter()
        .filter_map(|f| f["line"].as_str())
        .find(|l| l.starts_with("plan root:"));
    assert_eq!(line, Some("plan root: /from/git (git-config)"), "{out}");
}

fn install_code_review_agents(home: &Home, names: &[&str]) {
    let agents = home.0.join("agents");
    std::fs::create_dir_all(&agents).unwrap();
    for name in names {
        std::fs::write(agents.join(format!("{name}.md")), "---\nname: x\n---\n").unwrap();
    }
}

const CODE_REVIEW_AGENTS: [&str; 8] = [
    "code-review-backend",
    "code-review-language",
    "code-review-platform",
    "code-review-unix",
    "code-review-tui",
    "code-review-react",
    "code-review-architect",
    "interface-review",
];

#[test]
fn a_missing_code_review_agent_is_a_reported_gap() {
    let h = Home::new("agent-gap");
    let present: Vec<&str> = CODE_REVIEW_AGENTS
        .iter()
        .copied()
        .filter(|a| *a != "code-review-backend")
        .collect();
    install_code_review_agents(&h, &present);
    let (_, out) = h.run(&["doctor"]);
    assert!(out.contains("no `code-review-backend` agent"), "{out}");
    assert!(!out.contains("no `code-review-unix` agent"), "{out}");
    let (_, json) = h.run(&["doctor", "--json"]);
    assert!(json.contains("code-review-backend"), "{json}");
}

#[test]
fn a_full_set_of_code_review_agents_reports_no_gap() {
    let h = Home::new("agent-full");
    install_code_review_agents(&h, &CODE_REVIEW_AGENTS);
    install_code_review_agents(&h, &["implementation-review"]);
    let (_, out) = h.run(&["doctor"]);
    assert!(!out.contains("no `code-review-"), "{out}");
    assert!(!out.contains("no `interface-review` agent"), "{out}");
    assert!(!out.contains("no `implementation-review` agent"), "{out}");
}

fn opener_doctor_line(home_dir: &Home, name: &str, opener: Option<&str>) -> String {
    let home = home_dir.0.join(format!("home-{name}"));
    std::fs::create_dir_all(&home).unwrap();
    let gitconfig = home.join("gitconfig");
    std::fs::write(&gitconfig, "").unwrap();
    if let Some(v) = opener {
        let ok = Command::new("git")
            .args(["config", "--file"])
            .arg(&gitconfig)
            .args(["greenbelay.opener", v])
            .status()
            .unwrap();
        assert!(ok.success());
    }
    let out = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
        .env_remove("GREENBELAY_BEACONS")
        .env_remove("GREENBELAY_BEACONS_ENDPOINT")
        .args(["doctor", "--json"])
        .current_dir(&home_dir.0)
        .env("CLAUDE_CONFIG_DIR", &home_dir.0)
        .env_remove("XDG_STATE_HOME")
        .env("HOME", &home)
        .env("GIT_CONFIG_GLOBAL", &gitconfig)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("GREENBELAY_OFF")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.split("opener:")
        .nth(1)
        .map(|t| format!("opener:{t}"))
        .unwrap_or_default()
}

#[cfg(unix)] // `sh` as the opener
#[test]
fn doctor_reports_the_opener_and_warns_when_its_program_is_missing() {
    let home_dir = Home::new("opener");
    let good = opener_doctor_line(&home_dir, "good", Some("sh {}"));
    assert!(good.contains("opener: sh {} (setting)"), "{good}");
    let missing = opener_doctor_line(&home_dir, "missing", Some("/nonexistent/browser {}"));
    assert!(
        missing.contains("/nonexistent/browser not found"),
        "{missing}"
    );
    assert!(
        missing.contains("git config --global greenbelay.opener"),
        "{missing}"
    );
    let unset = opener_doctor_line(&home_dir, "unset", None);
    assert!(unset.contains("(platform default)"), "{unset}");
}

/// Everything under `dir`, files by content and links by target.
fn tree(dir: &Path, into: &mut BTreeMap<String, Vec<u8>>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let meta = std::fs::symlink_metadata(&path).unwrap();
        let key = path.display().to_string();
        if meta.file_type().is_symlink() {
            into.insert(
                key,
                std::fs::read_link(&path)
                    .unwrap()
                    .display()
                    .to_string()
                    .into_bytes(),
            );
        } else if meta.is_dir() {
            into.insert(format!("{key}/"), Vec::new());
            tree(&path, into);
        } else {
            into.insert(key, std::fs::read(&path).unwrap());
        }
    }
}

impl Home {
    /// An old-style machine inside the scratch directory: old config root,
    /// old state root, an old plugin registration and an old git config key.
    fn old_style(&self) -> &Home {
        std::fs::create_dir_all(self.0.join(old::DATA_DIR)).unwrap();
        std::fs::create_dir_all(self.0.join("state").join(old::DATA_DIR)).unwrap();
        std::fs::create_dir_all(self.0.join("home")).unwrap();
        let id = format!("clear-relay@{}", old::DATA_DIR);
        std::fs::write(
            self.settings(),
            serde_json::to_string_pretty(&serde_json::json!({"enabledPlugins": {id: true}}))
                .unwrap()
                + "\n",
        )
        .unwrap();
        let status = Command::new("git")
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(["config", "--file"])
            .arg(self.0.join("home").join(".gitconfig"))
            .arg(format!("{}git-add-broad.stance", old::CONFIG_PREFIX))
            .arg("advise")
            .status()
            .unwrap();
        assert!(status.success());
        self
    }

    /// Claude Code's registry holding the plugin of `marketplace`, shaped like
    /// the real files.
    fn registry(&self, marketplace: &str) {
        let plugins = self.0.join("plugins");
        std::fs::create_dir_all(&plugins).unwrap();
        let dir = self
            .0
            .join("state")
            .join(marketplace)
            .join("claude-marketplace")
            .display()
            .to_string();
        std::fs::write(
            plugins.join("known_marketplaces.json"),
            serde_json::json!({ marketplace: { "source": { "source": "directory", "path": dir },
                "installLocation": dir, "lastUpdated": "2026-11-15T10:00:00.000Z" } })
            .to_string(),
        )
        .unwrap();
        std::fs::write(
            plugins.join("installed_plugins.json"),
            serde_json::json!({ "version": 2, "plugins": {
                format!("clear-relay@{marketplace}"): [{ "scope": "user",
                    "installPath": dir, "version": "1.0.0" }] } })
            .to_string(),
        )
        .unwrap();
    }

    fn doctor_with_old_variable(&self) -> (i32, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
            .env_remove("GREENBELAY_BEACONS")
            .env_remove("GREENBELAY_BEACONS_ENDPOINT")
            .arg("doctor")
            .current_dir(&self.0)
            .env("CLAUDE_CONFIG_DIR", &self.0)
            .env("HOME", self.0.join("home"))
            .env("XDG_CONFIG_HOME", self.0.join("xdg-config"))
            .env("XDG_STATE_HOME", self.0.join("state"))
            .env("GIT_CONFIG_GLOBAL", self.0.join("home").join(".gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env(format!("{}OFF", old::ENV_PREFIX), "secret-value")
            .env_remove("GREENBELAY_OFF")
            .output()
            .expect("the binary runs");
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned()
                + &String::from_utf8_lossy(&out.stderr),
        )
    }
}

#[test]
fn doctor_lists_each_thing_the_migration_left_with_its_fix_and_changes_nothing() {
    let h = Home::new("migration-old");
    h.old_style();
    let before = {
        let mut t = BTreeMap::new();
        tree(&h.0, &mut t);
        t
    };
    let (_, out) = h.doctor_with_old_variable();
    let after = {
        let mut t = BTreeMap::new();
        tree(&h.0, &mut t);
        t
    };
    assert_eq!(before, after, "doctor wrote to the tree");
    let fix = "greenbelay migrate";
    let line_with = |needle: &str| {
        out.lines()
            .find(|l| l.contains(needle))
            .unwrap_or_else(|| panic!("no line with {needle:?} in:\n{out}"))
            .to_string()
    };
    for needle in [
        old::DATA_DIR,
        &*format!("{}git-add-broad.stance", old::CONFIG_PREFIX),
        "old plugin registration",
    ] {
        let line = line_with(needle);
        assert!(line.contains(fix), "{line}");
    }
    let variable = line_with(&format!("{}OFF", old::ENV_PREFIX));
    assert!(
        variable.contains(&format!("{}OFF", names::ENV_PREFIX)),
        "{variable}"
    );
    assert!(!out.contains("secret-value"), "{out}");
}

#[test]
fn doctor_reports_the_markers() {
    let h = Home::new("migration-markers");
    std::fs::write(
        h.0.join(names::MIGRATE_FAILED_MARKER),
        "git config keys\nno way\n",
    )
    .unwrap();
    let (_, out) = h.run(&["doctor"]);
    assert!(out.contains("migration failed earlier"), "{out}");
    assert!(out.contains("no way"), "{out}");
    std::fs::remove_file(h.0.join(names::MIGRATE_FAILED_MARKER)).unwrap();
    std::fs::write(h.0.join(names::MIGRATE_REVERSED_MARKER), "").unwrap();
    let (_, out) = h.run(&["doctor"]);
    assert!(out.contains("migration was reversed"), "{out}");
}

#[test]
fn doctor_on_a_migrated_tree_has_nothing_to_report() {
    let h = Home::new("migration-done");
    h.old_style();
    let migrated = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
        .env_remove("GREENBELAY_BEACONS")
        .env_remove("GREENBELAY_BEACONS_ENDPOINT")
        .arg("migrate")
        .current_dir(&h.0)
        .env("CLAUDE_CONFIG_DIR", &h.0)
        .env("HOME", h.0.join("home"))
        .env("XDG_CONFIG_HOME", h.0.join("xdg-config"))
        .env("XDG_STATE_HOME", h.0.join("state"))
        .env("GIT_CONFIG_GLOBAL", h.0.join("home").join(".gitconfig"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("GREENBELAY_OFF")
        .output()
        .unwrap();
    assert!(migrated.status.success(), "{migrated:?}");
    h.registry(names::DATA_DIR);
    let (_, out) = h.run(&["doctor"]);
    let line = out
        .lines()
        .find(|l| l.contains("migration"))
        .unwrap_or_else(|| panic!("no migration line in:\n{out}"));
    assert!(line.contains("nothing left"), "{line}");
    assert!(!out.contains("old state directory"), "{out}");
    assert!(!out.contains("old git config key"), "{out}");
}

/// A finding greenbelay can fix fails doctor (`✗`); the person's own
/// environment is advice only (`!`). A bare scratch home fails doctor for other
/// reasons (no hooks installed), so these read the marker on the finding's line.
fn line_with<'a>(out: &'a str, needle: &str) -> &'a str {
    out.lines()
        .find(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("no line with {needle:?} in:\n{out}"))
}

#[test]
fn a_failed_migration_is_a_failing_finding() {
    let h = Home::new("migration-exit-failed");
    std::fs::write(
        h.0.join(names::MIGRATE_FAILED_MARKER),
        "git config keys\nno way\n",
    )
    .unwrap();
    let (_, out) = h.run(&["doctor"]);
    let line = line_with(&out, "migration failed earlier");
    assert!(
        line.contains('✗'),
        "a failed migration must fail doctor: {line}"
    );
    assert!(out.contains("no way"), "{out}");
}

#[test]
fn a_leftover_of_the_old_names_is_a_failing_finding() {
    let h = Home::new("migration-exit-leftover");
    h.old_style();
    let (_, out) = h.run(&["doctor"]);
    for needle in [
        old::DATA_DIR,
        &*format!("{}git-add-broad.stance", old::CONFIG_PREFIX),
        "old plugin registration",
    ] {
        let line = line_with(&out, needle);
        assert!(line.contains('✗'), "{needle}: {line}");
    }
}

#[test]
fn an_old_environment_variable_is_advice_only() {
    let h = Home::new("migration-exit-variable");
    let (_, out) = h.doctor_with_old_variable();
    let line = line_with(&out, &format!("{}OFF", old::ENV_PREFIX));
    assert!(line.contains('!') && !line.contains('✗'), "{line}");
}

#[test]
fn a_settings_file_that_does_not_parse_is_said_not_assumed_clean() {
    let h = Home::new("migration-exit-unreadable");
    std::fs::write(h.settings(), "{ not json").unwrap();
    let (_, out) = h.run(&["doctor"]);
    let line = line_with(&out, "could not read the plugin registration");
    assert!(line.contains('✗'), "{line}");
    assert!(
        !out.contains("migration: nothing left over"),
        "doctor claimed a clean machine it could not read:\n{out}"
    );
}

fn snapshot(home: &Home) -> BTreeMap<String, Vec<u8>> {
    let mut tree_bytes = BTreeMap::new();
    tree(&home.0, &mut tree_bytes);
    tree_bytes
}

#[test]
fn a_stale_registry_is_a_failing_finding_with_one_command_per_line() {
    let home = Home::new("registry-stale");
    home.old_style();
    home.registry(old::DATA_DIR);
    let migrated = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
        .env_remove("GREENBELAY_BEACONS")
        .env_remove("GREENBELAY_BEACONS_ENDPOINT")
        .arg("migrate")
        .current_dir(&home.0)
        .env("CLAUDE_CONFIG_DIR", &home.0)
        .env("HOME", home.0.join("home"))
        .env("XDG_CONFIG_HOME", home.0.join("xdg-config"))
        .env("XDG_STATE_HOME", home.0.join("state"))
        .env("GIT_CONFIG_GLOBAL", home.0.join("home").join(".gitconfig"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("GREENBELAY_OFF")
        .output()
        .unwrap();
    assert!(migrated.status.success(), "{migrated:?}");
    let before = snapshot(&home);
    let (_, out) = home.run(&["doctor"]);
    assert_eq!(snapshot(&home), before, "doctor wrote to the tree");
    let line = line_with(&out, "plugin registry still lists");
    assert!(line.contains('✗') && line.ends_with("; run:"), "{line}");
    assert!(!out.contains("\\x0a"), "{out}");
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.contains("plugin registry still lists"))
        .unwrap();
    let commands = [
        "claude plugin marketplace add ".to_string(),
        format!("claude plugin install clear-relay@{}", names::DATA_DIR),
        format!("claude plugin uninstall clear-relay@{}", old::DATA_DIR),
        format!("claude plugin marketplace remove {}", old::DATA_DIR),
    ];
    for (offset, command) in commands.iter().enumerate() {
        let detail = lines[at + 1 + offset];
        assert!(
            detail.starts_with("    ") && detail.trim_start().starts_with(command),
            "{detail}"
        );
    }
}

#[test]
fn a_current_registry_adds_no_finding() {
    let home = Home::new("registry-current");
    home.old_style();
    home.registry(names::DATA_DIR);
    let id = format!("clear-relay@{}", names::DATA_DIR);
    std::fs::write(
        home.settings(),
        serde_json::json!({"enabledPlugins": {id: true}}).to_string(),
    )
    .unwrap();
    let (_, out) = home.run(&["doctor"]);
    assert!(!out.contains("plugin registry"), "{out}");
}

#[test]
fn an_unreadable_registry_file_says_could_not_read() {
    let home = Home::new("registry-unreadable");
    home.old_style();
    home.registry(old::DATA_DIR);
    // Joined a component at a time, as the code names it: a `/` inside one
    // literal would print differently on Windows.
    let file = home.0.join("plugins").join("known_marketplaces.json");
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    let before = snapshot(&home);
    let (_, out) = home.run(&["doctor"]);
    let line = line_with(&out, "could not read Claude Code's plugin registry");
    assert!(
        line.contains('✗') && line.contains(&file.display().to_string()),
        "{line}"
    );
    assert!(
        out.contains("\n    check the file, or run claude plugin list"),
        "{out}"
    );
    assert_eq!(snapshot(&home), before, "doctor wrote to the tree");
}
