//! Beacons end to end (ADR-0090): the consent gate, the spool, the two events,
//! and `doctor`'s line. The hook is driven as a real process, so consent is
//! the environment a hook would see.

#![cfg(unix)] // the spool, its lock and its modes are unix files

use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use greenbelay_guard::beacon::{self, Dropped, Limits};
use greenbelay_guard::journal::{self, Bucket};
use serde_json::Value;

mod common;

const ENDPOINT: &str = "https://collector.example:4318/v1/secret-path";
const ON: &[(&str, &str)] = &[
    ("GREENBELAY_BEACONS_ENDPOINT", ENDPOINT),
    ("GREENBELAY_BEACONS", "on"),
];
/// sha256 of "-", the repository name of a `/tmp` outside any repository.
const TMP_REPO_HASH: &str =
    "sha256:3973e022e93220f9212c18d0d0c543ae7c309e46640da93a4a0314de999f5112";
/// A name, the environment, and the machine's git config.
type OffCase<'a> = (String, Vec<(&'a str, &'a str)>, &'a str);

const SECRET_COMMAND_WORD: &str = "origin";

struct Rig(PathBuf);

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Rig {
    fn new(name: &str) -> Rig {
        let dir =
            std::env::temp_dir().join(format!("greenbelay-beacons-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir); // a stale scratch directory may not exist
        std::fs::create_dir_all(dir.join("work")).expect("scratch dir");
        std::fs::create_dir_all(dir.join("home")).expect("scratch home");
        Rig(dir)
    }

    fn data(&self) -> PathBuf {
        self.0.join(greenbelay_guard::names::DATA_DIR)
    }

    fn spool(&self) -> PathBuf {
        self.data().join(beacon::SPOOL_FILE)
    }

    fn command(&self, gitconfig: &str) -> Command {
        let config_file = self.0.join("gitconfig");
        std::fs::write(&config_file, gitconfig).expect("gitconfig");
        let mut command = Command::new(env!("CARGO_BIN_EXE_greenbelay"));
        command
            .current_dir(&self.0)
            .env("CLAUDE_CONFIG_DIR", &self.0)
            .env("HOME", self.0.join("home"))
            .env("XDG_STATE_HOME", self.0.join("state"))
            .env("GIT_CONFIG_GLOBAL", config_file)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("NO_COLOR", "1")
            .env_remove("GREENBELAY_OFF")
            .env_remove("GREENHARNESS_HOST_SLOT")
            .env_remove("GREENBELAY_BEACONS")
            .env_remove("GREENBELAY_BEACONS_ENDPOINT")
            .env_remove("OTEL_SDK_DISABLED");
        command
    }

    fn hook_with(&self, payload: &str, env: &[(&str, &str)], gitconfig: &str) -> Out {
        let mut command = self.command(gitconfig);
        command.arg("hook").envs(env.iter().copied());
        run_with_stdin(command, payload)
    }

    fn hook(&self, payload: &str, env: &[(&str, &str)]) -> Out {
        self.hook_with(payload, env, "")
    }

    fn doctor(&self, env: &[(&str, &str)]) -> String {
        let mut command = self.command("");
        command.arg("doctor").envs(env.iter().copied());
        let out = command.output().expect("doctor runs");
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
    }

    fn lines(&self) -> Vec<Value> {
        let text = std::fs::read_to_string(self.spool()).unwrap_or_default();
        text.lines()
            .map(|line| serde_json::from_str(line).expect("every spool line is JSON"))
            .collect()
    }

    fn session_start(&self) -> String {
        format!(
            r#"{{"hook_event_name":"SessionStart","source":"startup","session_id":"sess1234","cwd":{:?}}}"#,
            self.0.join("work").to_string_lossy()
        )
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0); // cleanup is best effort
    }
}

fn run_with_stdin(mut command: Command, payload: &str) -> Out {
    let mut child = command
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
    Out {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn denied_bash() -> String {
    format!(
        r#"{{"hook_event_name":"PreToolUse","tool_name":"Bash","cwd":"/tmp",
             "session_id":"sess1234","tool_use_id":"t1","permission_mode":"default",
             "tool_input":{{"command":{}}}}}"#,
        Value::String(format!(
            "git push {SECRET_COMMAND_WORD} main 2>&1 | tail -5"
        ))
    )
}

fn no_beacon_files(rig: &Rig) {
    for name in [beacon::SPOOL_FILE, beacon::LOCK_FILE, beacon::ROTATED_FILE] {
        assert!(!rig.data().join(name).exists(), "{name} was created");
    }
}

// The field checks of harness-beacon.schema.json, by hand: the schema is data
// in governance-contract and this repository imports none of its code.

fn is_uuid(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    parts.iter().map(|p| p.len()).collect::<Vec<_>>() == [8, 4, 4, 4, 12]
        && text.chars().all(|c| c == '-' || c.is_ascii_hexdigit())
}

fn is_timestamp(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() >= 20
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b'T'
        && bytes[13] == b':'
        && bytes[16] == b':'
        && (text.ends_with('Z') || text[19..].contains(['+', '-']))
}

fn is_repo(text: &str) -> bool {
    match text.split_once(':') {
        Some(("sha256", hex)) => {
            hex.len() == 64 && hex.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
        }
        Some(("allowlisted", name)) => {
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        }
        _ => false,
    }
}

fn check_beacon(beacon: &Value) -> Result<(), String> {
    let object = beacon.as_object().ok_or("not an object")?;
    let text = |key: &str| -> Result<&str, String> {
        match object.get(key) {
            Some(Value::String(s)) if !s.is_empty() => Ok(s),
            other => Err(format!("{key} is {other:?}")),
        }
    };
    let mut allowed: BTreeSet<&str> = [
        "event",
        "event_id",
        "occurred_at",
        "session_id",
        "tool_use_id",
        "tool",
        "arm",
        "repo",
        "dedup_key",
    ]
    .into();
    if !is_uuid(text("event_id")?) {
        return Err("event_id is not a uuid".into());
    }
    if !is_timestamp(text("occurred_at")?) {
        return Err("occurred_at is not RFC 3339".into());
    }
    if !is_repo(text("repo")?) {
        return Err("repo is not hashed or allowlisted".into());
    }
    for key in ["session_id", "tool", "arm", "dedup_key"] {
        text(key)?;
    }
    match object.get("tool_use_id") {
        None | Some(Value::Null) => {}
        Some(Value::String(s)) if !s.is_empty() => {}
        other => return Err(format!("tool_use_id is {other:?}")),
    }
    match text("event")? {
        "harness.load" => {
            allowed.extend(["parts", "version", "rules_sha", "rules", "machine"]);
            if object.get("tool_use_id").is_some_and(|v| !v.is_null()) {
                return Err("a load carries no tool_use_id".into());
            }
            let parts = object
                .get("parts")
                .and_then(Value::as_array)
                .ok_or("parts missing")?;
            let unique: BTreeSet<_> = parts.iter().map(Value::to_string).collect();
            if unique.len() != parts.len()
                || parts.iter().any(|p| p.as_str().is_none_or(str::is_empty))
            {
                return Err("parts are not unique non-empty strings".into());
            }
            if object.contains_key("version") {
                text("version")?;
            }
            if object.contains_key("rules_sha") {
                let sha = text("rules_sha")?;
                let hex = sha.strip_prefix("sha256:").ok_or("rules_sha prefix")?;
                if hex.len() != 64 || !hex.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')) {
                    return Err("rules_sha is not a sha256".into());
                }
            }
            if object.contains_key("machine") {
                let machine = text("machine")?;
                let hex = machine.strip_prefix("sha256:").ok_or("machine prefix")?;
                if hex.len() != 64 || !hex.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')) {
                    return Err("machine is not a sha256".into());
                }
            }
            if let Some(rules) = object.get("rules") {
                let rules = rules.as_object().ok_or("rules is not an object")?;
                if rules.values().any(|v| v.as_str().is_none_or(str::is_empty)) {
                    return Err("a rule has an empty stance".into());
                }
            }
        }
        "harness.fire" => {
            allowed.extend(["rule", "verdict"]);
            text("rule")?;
            if !matches!(text("verdict")?, "pass" | "warn" | "block") {
                return Err("verdict is outside the enum".into());
            }
        }
        other => return Err(format!("unknown event {other}")),
    }
    match object.keys().find(|k| !allowed.contains(k.as_str())) {
        Some(extra) => Err(format!("extra property {extra}")),
        None => Ok(()),
    }
}

/// The conformance battery's valid cases (governance-contract), and three of
/// its refusals, run through the same field checks as the spool's own lines.
#[test]
fn the_field_checks_agree_with_the_conformance_battery() {
    let common = r#""event_id":"0b6f2e1a-3c4d-4e5f-8a9b-1c2d3e4f5a6b","occurred_at":"2026-11-29T10:00:00+01:00","session_id":"sess-7f3a","tool":"greenbelay","arm":"control","dedup_key":"sess-7f3a:greenbelay:fire:1""#;
    let hashed = format!("sha256:{}", "3f1c9a7e".repeat(8));
    let valid = [
        format!(
            r#"{{{common},"repo":"allowlisted:blue-factory","event":"harness.load","tool_use_id":null,"parts":["greenbelay","greengate"]}}"#
        ),
        format!(
            r#"{{{common},"repo":"{hashed}","event":"harness.fire","tool_use_id":"toolu_01AbC","rule":"git.no-force-push","verdict":"block"}}"#
        ),
        format!(
            r#"{{{common},"repo":"{hashed}","event":"harness.load","tool_use_id":null,"parts":["greenbelay"],"version":"6.19.0","rules_sha":"{hashed}","rules":{{"pipe-to-tail":"deny"}}}}"#
        ),
    ];
    for case in &valid {
        let beacon: Value = serde_json::from_str(case).unwrap();
        // The third case's rules_sha is the hashed repo: same shape.
        assert_eq!(check_beacon(&beacon), Ok(()), "{case}");
    }
    let invalid = [
        format!(
            r#"{{{common},"repo":"{hashed}","event":"harness.fire","rule":"x","verdict":"block","command":"git push"}}"#
        ),
        format!(
            r#"{{{common},"repo":"/home/me/project","event":"harness.fire","rule":"x","verdict":"block"}}"#
        ),
        format!(
            r#"{{{common},"repo":"{hashed}","event":"harness.fire","rule":"x","verdict":"maybe"}}"#
        ),
    ];
    for case in &invalid {
        let beacon: Value = serde_json::from_str(case).unwrap();
        assert!(check_beacon(&beacon).is_err(), "{case}");
    }
}

#[test]
fn consent_writes_a_valid_fire_line_with_no_command_and_no_endpoint() {
    let rig = Rig::new("fire");
    let out = rig.hook(&denied_bash(), ON);
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("deny"), "{}", out.stdout);
    assert_eq!(out.stderr, "");
    let lines = rig.lines();
    assert_eq!(lines.len(), 1, "{lines:?}");
    let fire = &lines[0];
    assert_eq!(check_beacon(fire), Ok(()));
    assert_eq!(fire["event"], "harness.fire");
    assert_eq!(fire["rule"], "pipe-to-tail");
    assert_eq!(fire["verdict"], "block");
    assert_eq!(fire["arm"], "live");
    assert_eq!(fire["session_id"], "sess1234");
    assert_eq!(fire["tool"], "greenbelay");
    assert_eq!(fire["tool_use_id"], "t1");
    assert_eq!(fire["repo"], TMP_REPO_HASH);
    let event_id = fire["event_id"].as_str().unwrap();
    assert_eq!(
        fire["dedup_key"],
        format!("sess1234:pipe-to-tail:{event_id}").as_str()
    );
    let raw = std::fs::read_to_string(rig.spool()).unwrap();
    for leaked in [
        SECRET_COMMAND_WORD,
        "tail -5",
        "collector.example",
        "secret-path",
    ] {
        assert!(!raw.contains(leaked), "{leaked} reached the spool: {raw}");
    }
    use std::os::unix::fs::PermissionsExt;
    for name in [beacon::SPOOL_FILE, beacon::LOCK_FILE] {
        let mode = std::fs::metadata(rig.data().join(name))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "{name}");
    }
}

#[test]
fn session_start_with_consent_writes_one_valid_load_line() {
    let rig = Rig::new("load");
    let out = rig.hook(&rig.session_start(), ON);
    assert_eq!(out.stderr, "");
    let lines = rig.lines();
    assert_eq!(lines.len(), 1, "{lines:?}");
    let load = &lines[0];
    assert_eq!(check_beacon(load), Ok(()));
    assert_eq!(load["event"], "harness.load");
    assert_eq!(load["parts"], serde_json::json!(["greenbelay"]));
    assert_eq!(load["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(load["dedup_key"], "sess1234:greenbelay:load");
    assert_eq!(load["tool_use_id"], Value::Null);
    assert_eq!(load["repo"].as_str().unwrap().len(), "sha256:".len() + 64);
    let rules = load["rules"].as_object().unwrap();
    assert_eq!(rules["pipe-to-tail"], "deny");
    assert!(
        rules.contains_key("work-owner"),
        "a separately dispatched rule"
    );
    assert!(
        rules.contains_key("push-landed"),
        "an assertion is in the inventory"
    );
}

#[test]
fn without_consent_nothing_is_spooled_locked_or_changed() {
    let on = Rig::new("no-consent-on");
    let decided_on = on.hook(&denied_bash(), ON);
    for (name, env) in [
        ("none", Vec::new()),
        (
            "endpoint only",
            vec![("GREENBELAY_BEACONS_ENDPOINT", ENDPOINT)],
        ),
        ("opt-in only", vec![("GREENBELAY_BEACONS", "on")]),
        (
            "empty endpoint",
            vec![
                ("GREENBELAY_BEACONS_ENDPOINT", "  "),
                ("GREENBELAY_BEACONS", "on"),
            ],
        ),
    ] {
        let rig = Rig::new(&format!("no-consent-{}", name.replace(' ', "-")));
        let out = rig.hook(&denied_bash(), &env);
        no_beacon_files(&rig);
        assert!(
            rig.data().join("journal.log").exists(),
            "{name}: the journal still records"
        );
        assert_eq!(out.stdout, decided_on.stdout, "{name}");
        assert_eq!(out.code, decided_on.code, "{name}");
        let start = rig.hook(&rig.session_start(), &env);
        no_beacon_files(&rig);
        assert!(
            rig.data().join("heartbeat").exists(),
            "{name}: the heartbeat still lands"
        );
        assert_eq!(start.stderr, "", "{name}");
    }
}

#[test]
fn each_off_switch_and_unrecognised_value_beats_consent() {
    let with = |key: &'static str, value: &'static str| {
        vec![
            ("GREENBELAY_BEACONS_ENDPOINT", ENDPOINT),
            ("GREENBELAY_BEACONS", "on"),
            (key, value),
        ]
    };
    let mut cases: Vec<OffCase> = vec![
        (
            "otel disabled".into(),
            with("OTEL_SDK_DISABLED", "true"),
            "",
        ),
        (
            "otel disabled shouted".into(),
            with("OTEL_SDK_DISABLED", " TRUE "),
            "",
        ),
        (
            "git config false".into(),
            ON.to_vec(),
            "[greenbelay]\n\tbeacons = false\n",
        ),
        (
            "git config no".into(),
            ON.to_vec(),
            "[greenbelay]\n\tbeacons = no\n",
        ),
    ];
    for value in [
        "0", "off", "OFF", " Off ", "false", "no", "yes", "1", "maybe", "true", "",
    ] {
        cases.push((
            format!("opt-in {value:?}"),
            vec![
                ("GREENBELAY_BEACONS_ENDPOINT", ENDPOINT),
                ("GREENBELAY_BEACONS", value),
            ],
            "",
        ));
    }
    for (index, (name, env, gitconfig)) in cases.iter().enumerate() {
        let rig = Rig::new(&format!("off-{index}"));
        let fired = rig.hook_with(&denied_bash(), env, gitconfig);
        let started = rig.hook_with(&rig.session_start(), env, gitconfig);
        no_beacon_files(&rig);
        assert!(rig.data().join("journal.log").exists(), "{name}");
        assert_eq!(fired.stderr, "", "{name}");
        assert_eq!(started.stderr, "", "{name}");
        assert!(fired.stdout.contains("deny"), "{name}: {}", fired.stdout);
    }
}

#[test]
fn an_unwritable_spool_changes_neither_the_decision_nor_stdout_nor_stderr() {
    let reference = Rig::new("unwritable-reference");
    let wanted = reference.hook(&denied_bash(), &[]);

    // The spool name is taken by a directory.
    let blocked = Rig::new("unwritable-dir");
    std::fs::create_dir_all(blocked.spool()).unwrap();
    let out = blocked.hook(&denied_bash(), ON);
    assert_eq!(
        (out.code, &out.stdout, &out.stderr),
        (wanted.code, &wanted.stdout, &String::new())
    );
    let start = blocked.hook(&blocked.session_start(), ON);
    assert_eq!(start.stderr, "");

    // The data directory's parent is a regular file.
    let parentless = Rig::new("unwritable-parent");
    std::fs::write(parentless.data(), "not a directory").unwrap();
    let out = parentless.hook(&denied_bash(), ON);
    assert_eq!(
        (out.code, &out.stdout, &out.stderr),
        (wanted.code, &wanted.stdout, &String::new())
    );
    let start = parentless.hook(&parentless.session_start(), ON);
    assert_eq!(start.stderr, "");
}

#[test]
fn load_rules_sha_is_the_releases_and_rules_are_the_machines() {
    let plain = Rig::new("stance-plain");
    plain.hook(&plain.session_start(), ON);
    let tuned = Rig::new("stance-tuned");
    tuned.hook_with(
        &tuned.session_start(),
        ON,
        "[greenbelay]\n\tstance = deny\n[greenbelay \"pipe-to-tail\"]\n\tstance = observe\n",
    );
    let (a, b) = (&plain.lines()[0], &tuned.lines()[0]);
    assert_eq!(
        a["rules_sha"], b["rules_sha"],
        "local stances do not move the release identity"
    );
    assert_ne!(a["rules"], b["rules"]);
    assert_eq!(b["rules"]["pipe-to-tail"], "observe");
}

/// A fake `git` that counts its calls and forwards to the real one, so a
/// hook's spawns can be counted.
fn counting_git(rig: &Rig) -> (PathBuf, PathBuf) {
    let bin = rig.0.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let log = rig.0.join("git-calls");
    let real = std::env::var("PATH")
        .unwrap_or_default()
        .split(':')
        .map(|d| Path::new(d).join("git"))
        .find(|p| p.is_file())
        .expect("a real git");
    common::write_fake(
        &bin.join("git"),
        &format!(
            "#!/bin/sh\necho call >> '{}'\nexec '{}' \"$@\"\n",
            log.display(),
            real.display()
        ),
    );
    (bin, log)
}

#[test]
fn no_consent_spawns_no_git_for_beacons() {
    let count = |name: &str, env: &[(&str, &str)]| {
        let rig = Rig::new(name);
        let (bin, log) = counting_git(&rig);
        let path = format!(
            "{}:{}",
            bin.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut env = env.to_vec();
        env.push(("PATH", &path));
        rig.hook(&rig.session_start(), &env);
        rig.hook(&denied_bash(), &env);
        std::fs::read_to_string(log).map_or(0, |text| text.lines().count())
    };
    let nothing = count("spawns-none", &[]);
    let endpoint = count(
        "spawns-endpoint",
        &[("GREENBELAY_BEACONS_ENDPOINT", ENDPOINT)],
    );
    let off = count(
        "spawns-off",
        &[
            ("GREENBELAY_BEACONS_ENDPOINT", ENDPOINT),
            ("GREENBELAY_BEACONS", "off"),
        ],
    );
    assert_eq!(endpoint, nothing, "an endpoint alone costs no spawn");
    assert_eq!(off, nothing, "an off switch costs no spawn");
}

/// Every `outcome` literal hook.rs writes goes through `Bucket::of`: only
/// `denied`, `advised`, `watched` (and an unconfirmed stance) are firings.
#[test]
fn every_outcome_literal_in_hook_rs_maps_through_bucket_of() {
    let source = include_str!("../src/hook.rs");
    let mut literals = BTreeSet::new();
    // Every string literal on a line that names or passes an outcome: the
    // field itself, the notes helpers and the stance-to-outcome matches.
    for line in source.lines() {
        let names_an_outcome = ["outcome", "note_with(", "journal_as(", "Stance::"]
            .iter()
            .any(|marker| line.contains(marker));
        if !names_an_outcome {
            continue;
        }
        for (index, part) in line.split('"').enumerate() {
            if index % 2 == 1 && !part.is_empty() && !part.contains(' ') {
                literals.insert(part.to_string());
            }
        }
    }
    for expected in ["denied", "advised", "watched"] {
        assert!(
            literals.contains(expected),
            "{expected} not found in {literals:?}"
        );
    }
    for literal in &literals {
        let bucket = Bucket::of("-", literal);
        let firing = matches!(literal.as_str(), "denied" | "advised" | "watched");
        assert_eq!(bucket.is_some(), firing, "outcome {literal:?}");
        assert!(Bucket::of("unconfirmed", literal).is_some(), "{literal}");
        assert!(Bucket::of("unverified", literal).is_some(), "{literal}");
    }
    assert_eq!(Bucket::of("deny", "denied"), Some(Bucket::Denied));
    assert_eq!(Bucket::of("advise", "advised"), Some(Bucket::Advised));
    assert_eq!(Bucket::of("observe", "watched"), Some(Bucket::Watched));
}

fn consenting_env(key: &str) -> Option<String> {
    match key {
        "GREENBELAY_BEACONS_ENDPOINT" => Some(ENDPOINT.to_string()),
        "GREENBELAY_BEACONS" => Some("on".to_string()),
        _ => None,
    }
}

fn entry<'a>(
    rule: &'a str,
    stance: &'a str,
    outcome: &'a str,
    session: &'a str,
) -> journal::Entry<'a> {
    journal::Entry {
        rule,
        stance,
        outcome,
        session,
        repo: "repo",
        mode: "default",
        excerpt: "git push",
    }
}

#[test]
fn only_firings_emit_and_each_bucket_has_its_verdict() {
    let rig = Rig::new("buckets");
    let data = rig.data();
    let cases = [
        ("denied", "deny", "denied", Some("block")),
        ("advised", "advise", "advised", Some("warn")),
        ("watched", "observe", "watched", Some("pass")),
        (
            "unconfirmed",
            "unconfirmed",
            "the_start_point_is_not_behind",
            Some("pass"),
        ),
        ("unverified", "unverified", "unchecked", Some("pass")),
        ("fixed", "fix", "fixed", Some("warn")),
        ("fix-dropped", "fix", "fix-dropped", Some("warn")),
        ("would-fix", "advise", "would-fix", None),
        ("fix-failed", "deny", "fix-failed", None),
        ("rules-checked", "-", "rules-checked", None),
        ("candidates-checked", "-", "candidates-checked", None),
        ("activity", "-", "unrecorded", None),
    ];
    for (rule, stance, outcome, verdict) in cases {
        let before = rig.lines().len();
        journal::record_in_with(
            &data,
            &entry(rule, stance, outcome, "sess"),
            &consenting_env,
        );
        let after = rig.lines();
        match verdict {
            Some(verdict) => {
                assert_eq!(after.len(), before + 1, "{outcome}");
                assert_eq!(after[before]["verdict"], verdict, "{outcome}");
                assert_eq!(after[before]["rule"], rule, "{outcome}");
            }
            None => assert_eq!(after.len(), before, "{outcome} is a note, not a firing"),
        }
    }
}

#[test]
fn the_doctor_probe_never_writes_a_beacon() {
    let rig = Rig::new("probe");
    let env = |key: &str| match key {
        k if k == journal::ENV_PROBE => Some("1".to_string()),
        other => consenting_env(other),
    };
    journal::record_in_with(
        &rig.data(),
        &entry("pipe-to-tail", "deny", "denied", "s"),
        &env,
    );
    no_beacon_files(&rig);
}

#[test]
fn event_ids_and_dedup_keys_are_distinct() {
    let ids: BTreeSet<String> = (0..1000).map(|_| beacon::event_id()).collect();
    assert_eq!(ids.len(), 1000);
    let rig = Rig::new("distinct");
    for _ in 0..40 {
        journal::record_in_with(
            &rig.data(),
            &entry("pipe-to-tail", "deny", "denied", "sess"),
            &consenting_env,
        );
    }
    let lines = rig.lines();
    assert_eq!(lines.len(), 40);
    let event_ids: BTreeSet<_> = lines.iter().map(|l| l["event_id"].to_string()).collect();
    let dedup: BTreeSet<_> = lines.iter().map(|l| l["dedup_key"].to_string()).collect();
    assert_eq!((event_ids.len(), dedup.len()), (40, 40));
}

fn fill_with_valid_lines(path: &Path, bytes: usize) {
    let line = "{\"event\":\"filler\"}\n";
    std::fs::write(path, line.repeat(bytes / line.len())).unwrap();
}

#[test]
fn the_spool_rotates_past_one_mebibyte_and_the_ring_deletes_its_oldest_generation() {
    let rig = Rig::new("rotate");
    std::fs::create_dir_all(rig.data()).unwrap();
    // A full ring: every generation present, each a different size, the live file past 1 MiB.
    for n in 1..=beacon::GENERATIONS {
        fill_with_valid_lines(&beacon::generation_path(&rig.data(), n), 1000 * n);
    }
    fill_with_valid_lines(&rig.spool(), 1024 * 1024 + 100);
    let len = |n: usize| {
        std::fs::metadata(beacon::generation_path(&rig.data(), n))
            .unwrap()
            .len()
    };
    let n = beacon::GENERATIONS;
    let before: Vec<u64> = (1..n).map(len).collect();
    let live = std::fs::metadata(rig.spool()).unwrap().len();
    let wanted = Rig::new("rotate-reference").hook(&denied_bash(), &[]);
    let out = rig.hook(&denied_bash(), ON);
    assert_eq!(len(1), live, ".1 is the old live file");
    for k in 2..=n {
        assert_eq!(len(k), before[k - 2], ".{k} is the old .{}", k - 1);
    }
    assert!(!beacon::generation_path(&rig.data(), beacon::GENERATIONS + 1).exists());
    assert_eq!(
        rig.lines().len(),
        1,
        "the live file holds the new line only"
    );
    assert_eq!(
        (out.code, out.stdout, out.stderr),
        (wanted.code, wanted.stdout, String::new()),
        "rotation changes no verdict"
    );
    let report = rig.doctor(ON);
    assert!(
        report.contains("32 rotated generations (keeps up to 32), oldest"),
        "{report}"
    );
    assert!(!report.contains("spool full"));
}

#[test]
fn twenty_parallel_hooks_across_a_rotation_leave_only_whole_lines() {
    let rig = Rig::new("parallel");
    std::fs::create_dir_all(rig.data()).unwrap();
    fill_with_valid_lines(&rig.spool(), 1024 * 1024 - 3000);
    let workers: Vec<_> = (0..20)
        .map(|_| {
            let mut command = rig.command("");
            command.arg("hook").envs(ON.iter().copied());
            let payload = denied_bash();
            std::thread::spawn(move || run_with_stdin(command, &payload))
        })
        .collect();
    for worker in workers {
        let out = worker.join().unwrap();
        assert_eq!((out.code, out.stderr.as_str()), (0, ""));
    }
    for name in [beacon::SPOOL_FILE, beacon::ROTATED_FILE] {
        let text = std::fs::read_to_string(rig.data().join(name)).unwrap_or_default();
        assert!(
            text.is_empty() || text.ends_with('\n'),
            "{name} ends mid-line"
        );
        for line in text.lines() {
            serde_json::from_str::<Value>(line).unwrap_or_else(|e| panic!("{name}: {e}: {line}"));
        }
    }
    assert!(
        !beacon::generation_path(&rig.data(), 2).exists(),
        "one rotation at most"
    );
}

#[test]
fn a_held_lock_drops_the_beacon_and_the_decision_is_unchanged() {
    let rig = Rig::new("contended");
    std::fs::create_dir_all(rig.data()).unwrap();
    let wanted = Rig::new("contended-reference").hook(&denied_bash(), &[]);
    let held = greenbelay_guard::lock::lock_within(
        &rig.data().join(beacon::LOCK_FILE),
        std::time::Duration::ZERO,
    )
    .unwrap()
    .expect("the lock is free");
    let out = rig.hook(&denied_bash(), ON);
    assert_eq!(
        (out.code, out.stdout.as_str(), out.stderr.as_str()),
        (wanted.code, wanted.stdout.as_str(), "")
    );
    assert!(!rig.spool().exists(), "a contended writer drops its beacon");
    drop(held);
    rig.hook(&denied_bash(), ON);
    assert_eq!(rig.lines().len(), 1, "a released lock lets the next one in");
}

/// Writers race rotation: with a ring long enough to prune nothing, every
/// accepted event is in exactly one generation, and nothing else is.
#[test]
fn accepted_events_reconcile_across_rotation() {
    let rig = Rig::new("reconcile");
    let dir = rig.data();
    let limits = Limits {
        rotate_at_bytes: 2_000,
        generations: 100,
    };
    let writers: Vec<_> = (0..6)
        .map(|writer| {
            let dir = dir.clone();
            std::thread::spawn(move || {
                let mut accepted = Vec::new();
                for n in 0..80 {
                    let id = format!("w{writer}-n{n}");
                    let line = format!("{{\"id\":\"{id}\",\"pad\":\"{}\"}}\n", "x".repeat(60));
                    match beacon::append_line(&dir, &line, limits) {
                        Ok(()) => accepted.push(id),
                        Err(Dropped::Contended) => {}
                        Err(other) => panic!("{other:?}"),
                    }
                }
                accepted
            })
        })
        .collect();
    let accepted: BTreeSet<String> = writers
        .into_iter()
        .flat_map(|w| w.join().unwrap())
        .collect();
    let mut seen: Vec<String> = Vec::new();
    let names = (1..=100)
        .map(|n| beacon::generation_path(&dir, n))
        .chain([dir.join(beacon::SPOOL_FILE)]);
    for name in names {
        let text = std::fs::read_to_string(&name).unwrap_or_default();
        seen.extend(text.lines().map(str::to_string));
    }
    let ids: Vec<String> = seen
        .iter()
        .map(|line| {
            serde_json::from_str::<Value>(line).expect("whole lines")["id"]
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(ids.len(), accepted.len(), "no event twice, none lost");
    assert_eq!(ids.into_iter().collect::<BTreeSet<_>>(), accepted);
    assert!(!accepted.is_empty());
}

#[test]
fn doctor_says_each_state_in_plain_text_under_80_columns() {
    let line_of = |out: &str, wanted: &str| -> String {
        out.lines()
            .find(|l| l.contains(wanted))
            .unwrap_or_else(|| panic!("no `{wanted}` in:\n{out}"))
            .to_string()
    };
    let rig = Rig::new("doctor-off");
    let out = rig.doctor(&[]);
    assert!(out.contains("beacons: off (no endpoint)"), "{out}");
    no_beacon_files(&rig);

    let out = rig.doctor(&[("GREENBELAY_BEACONS_ENDPOINT", ENDPOINT)]);
    assert!(out.contains("beacons: off (not opted in)"), "{out}");

    let out = rig.doctor(&[
        ("GREENBELAY_BEACONS_ENDPOINT", ENDPOINT),
        ("GREENBELAY_BEACONS", "off"),
    ]);
    assert!(out.contains("beacons: off by GREENBELAY_BEACONS"), "{out}");

    let out = rig.doctor(&[
        ("GREENBELAY_BEACONS_ENDPOINT", ENDPOINT),
        ("GREENBELAY_BEACONS", "on"),
        ("OTEL_SDK_DISABLED", "true"),
    ]);
    assert!(out.contains("beacons: off by OTEL_SDK_DISABLED"), "{out}");

    let out = rig.doctor(&[
        ("GREENBELAY_BEACONS_ENDPOINT", ENDPOINT),
        ("GREENBELAY_BEACONS", "yes"),
    ]);
    assert!(
        out.contains("beacons: off (GREENBELAY_BEACONS is \"yes\")"),
        "{out}"
    );

    let out = rig.doctor(ON);
    let on = line_of(&out, "beacons: on (spool ");
    assert!(on.contains("0 lines, last write "), "{on}");
    assert!(
        out.contains("beacons: endpoint host collector.example:4318"),
        "{out}"
    );
    assert!(
        !out.contains("secret-path"),
        "the endpoint path is never printed: {out}"
    );
    assert!(out.contains("sha256:"), "{out}");

    for (name, text) in [("off", rig.doctor(&[])), ("notes", out)] {
        for line in text
            .lines()
            .filter(|l| l.contains("beacons:") || l.contains("sha256:"))
        {
            if line.contains("spool ") {
                continue; // carries the scratch directory's path
            }
            assert!(line.chars().count() <= 80, "{name}: {line}");
        }
    }

    let blocked = Rig::new("doctor-unwritable");
    std::fs::create_dir_all(blocked.spool()).unwrap();
    let out = blocked.doctor(ON);
    assert!(out.contains("beacons: spool unwritable: "), "{out}");
}

#[test]
fn doctor_prints_the_same_rules_sha_the_load_beacon_carries() {
    let rig = Rig::new("doctor-sha");
    rig.hook(&rig.session_start(), ON);
    let sha = rig.lines()[0]["rules_sha"].as_str().unwrap().to_string();
    assert!(rig.doctor(&[]).contains(&sha));
}

/// The corpus check is the verdict backtest: the same reviewed judgements, the
/// same output, whether or not the operator opted in, and no spool is touched.
#[test]
fn the_corpus_check_is_identical_with_and_without_consent() {
    let rig = Rig::new("corpus");
    let run = |extra: &[(&str, &str)]| {
        let mut command = rig.command("");
        command
            .args(["corpus", "check"])
            .envs(extra.iter().copied());
        let out = command.output().expect("the binary runs");
        (
            out.status.code(),
            out.stdout,
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let off = run(&[]);
    let on = run(&[
        ("GREENBELAY_BEACONS", "on"),
        ("GREENBELAY_BEACONS_ENDPOINT", ENDPOINT),
    ]);
    assert_eq!(off, on);
    no_beacon_files(&rig);
}

/// A holder that dies releases the lock: the next hook takes it. While the
/// holder lives, a writer drops its beacon and exits 0 with the same Decision.
#[test]
fn a_killed_lock_holder_does_not_wedge_the_spool() {
    let rig = Rig::new("death");
    std::fs::create_dir_all(rig.data()).unwrap();
    let lock = rig.data().join(beacon::LOCK_FILE);
    let holder = Command::new("python3")
        .args([
            "-c",
            "import fcntl,sys,time\nf=open(sys.argv[1],'a')\nfcntl.flock(f,2)\nprint('held',flush=True)\ntime.sleep(60)",
        ])
        .arg(&lock)
        .stdout(Stdio::piped())
        .spawn();
    let mut holder = holder.expect("python3 holds the lock for the death test");
    let mut line = String::new();
    std::io::BufRead::read_line(
        &mut std::io::BufReader::new(holder.stdout.take().unwrap()),
        &mut line,
    )
    .unwrap();
    assert_eq!(line.trim(), "held");
    let held = rig.hook(&denied_bash(), ON);
    assert_eq!(held.code, 0);
    assert!(rig.lines().is_empty(), "contended: the beacon is dropped");
    holder.kill().unwrap();
    holder.wait().unwrap();
    let after = rig.hook(&denied_bash(), ON);
    assert_eq!(
        after.stdout, held.stdout,
        "the Decision does not depend on the lock"
    );
    assert_eq!(rig.lines().len(), 1, "a dead holder's lock is free");
}

fn fire_with_id(rig: &Rig, id: &str) -> Value {
    let _scope = beacon::CallScope::enter(Some(id));
    journal::record_in_with(
        &rig.data(),
        &entry("pipe-to-tail", "deny", "denied", "sess"),
        &consenting_env,
    );
    rig.lines().pop().expect("one fire line")
}

#[test]
fn a_fire_in_a_call_scope_carries_the_id_and_none_after_it() {
    let rig = Rig::new("scope-id");
    let fire = fire_with_id(&rig, "toolu_1");
    assert_eq!(check_beacon(&fire), Ok(()));
    assert_eq!(fire["tool_use_id"], "toolu_1");
    journal::record_in_with(
        &rig.data(),
        &entry("pipe-to-tail", "deny", "denied", "sess"),
        &consenting_env,
    );
    let lines = rig.lines();
    assert_eq!(lines.last().unwrap()["tool_use_id"], Value::Null);
}

#[test]
fn an_unfit_id_gives_null_and_the_beacon_is_still_spooled() {
    let rig = Rig::new("scope-bad-id");
    let too_long = "a".repeat(129);
    for id in [too_long.as_str(), "quote\"id", "new\nline", ""] {
        let before = rig.lines().len();
        let fire = fire_with_id(&rig, id);
        assert_eq!(rig.lines().len(), before + 1, "{id:?}");
        assert_eq!(fire["tool_use_id"], Value::Null, "{id:?}");
        assert_eq!(check_beacon(&fire), Ok(()), "{id:?}");
    }
}

#[test]
fn a_128_byte_id_keeps_one_valid_line_under_the_cap() {
    let rig = Rig::new("scope-128");
    let id = "a".repeat(128);
    let fire = fire_with_id(&rig, &id);
    assert_eq!(fire["tool_use_id"], id.as_str());
    let text = std::fs::read_to_string(rig.spool()).unwrap();
    assert_eq!(text.lines().count(), 1);
    assert!(text.ends_with('\n') && !text.ends_with("\n\n"));
    assert!(text.len() < 4096, "{}", text.len());
}

#[test]
fn a_hook_with_and_without_an_id_differs_only_in_the_spooled_id() {
    let with = Rig::new("hook-with-id");
    let out_with = with.hook(&denied_bash(), ON);
    let without = Rig::new("hook-without-id");
    let payload = denied_bash().replace(r#""tool_use_id":"t1","#, "");
    assert!(!payload.contains("tool_use_id"));
    let out_without = without.hook(&payload, ON);
    assert_eq!(
        (out_with.code, &out_with.stdout, &out_with.stderr),
        (out_without.code, &out_without.stdout, &out_without.stderr)
    );
    assert_eq!(with.lines()[0]["tool_use_id"], "t1");
    assert_eq!(without.lines()[0]["tool_use_id"], Value::Null);
    assert_eq!(check_beacon(&with.lines()[0]), Ok(()));
    assert_eq!(check_beacon(&without.lines()[0]), Ok(()));
}

/// The pinned battery's `rules_sha_vectors`: the release identity's text and
/// hash, recomputed from (id, default stance) pairs alone.
#[test]
fn rules_sha_matches_every_pinned_battery_vector() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/beacon-contract/harness-beacon.conformance.json"
    );
    let battery: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let vectors = battery["rules_sha_vectors"].as_array().unwrap();
    assert!(!vectors.is_empty());
    for vector in vectors {
        let rules = vector["rules"].as_object().unwrap();
        let pairs: Vec<(&str, &str)> = rules
            .iter()
            .map(|(id, stance)| (id.as_str(), stance.as_str().unwrap()))
            .collect();
        let name = &vector["name"];
        assert_eq!(
            beacon::rules_sha_text(&pairs),
            vector["text"].as_str().unwrap(),
            "{name}"
        );
        assert_eq!(
            beacon::rules_sha_of(&pairs),
            vector["rules_sha"].as_str().unwrap(),
            "{name}"
        );
    }
}

fn salt_of(rig: &Rig) -> PathBuf {
    rig.data().join(beacon::SALT_FILE)
}

fn machine_of(load: &Value) -> Option<String> {
    load.get("machine")?.as_str().map(str::to_string)
}

#[test]
fn machine_is_the_hash_of_the_salt_and_stable_across_sessions() {
    use std::os::unix::fs::PermissionsExt;
    let rig = Rig::new("machine-stable");
    rig.hook(&rig.session_start(), ON);
    rig.hook(&rig.session_start(), ON);
    let lines = rig.lines();
    assert_eq!(lines.len(), 2);
    for load in &lines {
        assert_eq!(check_beacon(load), Ok(()));
    }
    let machine = machine_of(&lines[0]).expect("a machine on the first load");
    assert_eq!(machine_of(&lines[1]), Some(machine.clone()));
    let salt = std::fs::read(salt_of(&rig)).unwrap();
    assert_eq!(salt.len(), 32);
    assert_eq!(
        std::fs::metadata(salt_of(&rig))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    assert_eq!(
        machine,
        format!(
            "sha256:{}",
            greenbelay_guard::sha256::hex(&greenbelay_guard::sha256::sha256(&salt))
        )
    );
    let strays: Vec<_> = std::fs::read_dir(rig.data())
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
        .collect();
    assert!(strays.is_empty(), "{strays:?}");
}

#[test]
fn deleting_the_salt_makes_a_new_machine() {
    let rig = Rig::new("machine-reset");
    rig.hook(&rig.session_start(), ON);
    std::fs::remove_file(salt_of(&rig)).unwrap();
    rig.hook(&rig.session_start(), ON);
    let lines = rig.lines();
    assert_ne!(machine_of(&lines[0]), None);
    assert_ne!(machine_of(&lines[0]), machine_of(&lines[1]));
    assert_ne!(machine_of(&lines[1]), None);
}

#[test]
fn no_consent_makes_no_salt() {
    let rig = Rig::new("machine-no-consent");
    rig.hook(&rig.session_start(), &[]);
    assert!(!salt_of(&rig).exists());
}

#[test]
fn an_unusable_salt_omits_machine_and_is_left_alone() {
    let rig = Rig::new("machine-unusable");
    std::fs::create_dir_all(rig.data()).unwrap();
    std::fs::write(salt_of(&rig), b"short").unwrap();
    rig.hook(&rig.session_start(), ON);
    assert_eq!(std::fs::read(salt_of(&rig)).unwrap(), b"short");
    // one byte too many is refused as well
    std::fs::write(salt_of(&rig), [1u8; 33]).unwrap();
    rig.hook(&rig.session_start(), ON);
    assert_eq!(std::fs::read(salt_of(&rig)).unwrap(), [1u8; 33]);
    // a symlink to a well-formed 32-byte file is not followed either
    let target = rig.0.join("elsewhere.salt");
    std::fs::write(&target, [7u8; 32]).unwrap();
    std::fs::remove_file(salt_of(&rig)).unwrap();
    std::os::unix::fs::symlink(&target, salt_of(&rig)).unwrap();
    rig.hook(&rig.session_start(), ON);
    assert_eq!(std::fs::read(&target).unwrap(), [7u8; 32]);
    let lines = rig.lines();
    assert_eq!(lines.len(), 3, "the load is still spooled");
    for load in &lines {
        assert_eq!(check_beacon(load), Ok(()));
        assert_eq!(machine_of(load), None);
    }
}

#[test]
fn failed_randomness_omits_machine_and_makes_no_salt() {
    let rig = Rig::new("machine-no-random");
    let got = beacon::machine_id_from(&rig.data(), |_| Err(std::io::Error::other("no entropy")));
    assert_eq!(got, None);
    assert!(!salt_of(&rig).exists());
}

#[test]
fn concurrent_first_loads_agree_on_one_machine_and_leave_no_temp_file() {
    let rig = Rig::new("machine-race");
    let dir = rig.data(); // does not exist yet
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let dir = dir.clone();
            std::thread::spawn(move || beacon::machine_id(&dir))
        })
        .collect();
    let values: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert!(values[0].is_some(), "{values:?}");
    assert!(values.iter().all(|v| *v == values[0]), "{values:?}");
    let names: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec![beacon::SALT_FILE.to_string()]);
}

#[test]
fn the_battery_machine_cases_pass_the_field_checks() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/beacon-contract/harness-beacon.conformance.json"
    );
    let battery: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let cases = battery["cases"].as_array().expect("cases");
    let with_machine: Vec<_> = cases
        .iter()
        .filter(|c| c["beacon"].get("machine").is_some() && c["expect"] == "valid")
        .collect();
    assert!(!with_machine.is_empty());
    for case in with_machine {
        assert_eq!(check_beacon(&case["beacon"]), Ok(()), "{}", case["name"]);
    }
    let refused: Vec<_> = cases
        .iter()
        .filter(|c| c["beacon"].get("machine").is_some() && c["expect"] != "valid")
        .collect();
    assert!(!refused.is_empty());
    for case in refused {
        assert!(check_beacon(&case["beacon"]).is_err(), "{}", case["name"]);
    }
}

#[test]
fn a_fifo_at_the_salt_path_never_blocks_the_hook() {
    let rig = Rig::new("machine-fifo");
    std::fs::create_dir_all(rig.data()).unwrap();
    let made = Command::new("mkfifo").arg(salt_of(&rig)).status().unwrap();
    assert!(made.success());
    let out = rig.hook(&rig.session_start(), ON); // would hang on an unguarded open
    assert_eq!(out.stderr, "");
    let lines = rig.lines();
    assert_eq!(lines.len(), 1);
    assert_eq!(machine_of(&lines[0]), None);
}
