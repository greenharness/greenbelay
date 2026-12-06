//! The pinned harness-beacon schema (ADR-0090), a Draft 2020-12 validator with
//! formats on, the pinned conformance battery, and the beacons greenbelay
//! really emits.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use jsonschema::{Draft, Validator};
use serde_json::Value;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> Value {
    let path = repo_root()
        .join("tests/fixtures/beacon-contract")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    serde_json::from_str(&text).expect("fixture is JSON")
}

fn validator() -> Validator {
    jsonschema::options()
        .with_draft(Draft::Draft202012)
        .should_validate_formats(true)
        .build(&fixture("harness-beacon.schema.json"))
        .expect("the pinned schema compiles")
}

#[test]
fn every_conformance_case_is_judged_as_the_battery_says() {
    let validator = validator();
    let battery = fixture("harness-beacon.conformance.json");
    let cases = battery["cases"].as_array().expect("cases");
    assert!(!cases.is_empty());
    for case in cases {
        let name = case["name"].as_str().unwrap_or("?");
        let accepted = validator.is_valid(&case["beacon"]);
        match case["expect"].as_str() {
            Some("valid") => assert!(accepted, "must accept: {name}"),
            Some("invalid") => assert!(!accepted, "must reject: {name}"),
            other => panic!("{name}: unknown expectation {other:?}"),
        }
    }
}

fn binary() -> PathBuf {
    if let Some(path) = std::env::var_os("GREENBELAY_BIN") {
        return PathBuf::from(path);
    }
    let root = repo_root();
    let status = Command::new(env!("CARGO"))
        .args(["build", "--locked", "--quiet"])
        .current_dir(&root)
        .status()
        .expect("cargo build runs");
    assert!(status.success(), "building greenbelay failed");
    root.join("target/debug/greenbelay")
}

fn hook(scratch: &Path, payload: &str) {
    let config = scratch.join("gitconfig");
    std::fs::write(&config, "").unwrap();
    let mut child = Command::new(binary())
        .arg("hook")
        .current_dir(scratch)
        .env("CLAUDE_CONFIG_DIR", scratch)
        .env("HOME", scratch.join("home"))
        .env("XDG_STATE_HOME", scratch.join("state"))
        .env("GIT_CONFIG_GLOBAL", &config)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("NO_COLOR", "1")
        .env_remove("GREENBELAY_OFF")
        .env_remove("GREENHARNESS_HOST_SLOT")
        .env_remove("OTEL_SDK_DISABLED")
        .env(
            "GREENBELAY_BEACONS_ENDPOINT",
            "https://collector.example:4318/v1/logs",
        )
        .env("GREENBELAY_BEACONS", "on")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the hook starts");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    child.wait_with_output().expect("the hook ends");
}

fn spooled_lines(scratch: &Path) -> Vec<Value> {
    let mut found = Vec::new();
    let mut stack = vec![scratch.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.file_name().is_some_and(|name| name == "beacons.jsonl") {
                for line in std::fs::read_to_string(&path).unwrap_or_default().lines() {
                    found.push(serde_json::from_str(line).expect("a spool line is JSON"));
                }
            }
        }
    }
    found
}

#[test]
fn the_beacons_greenbelay_emits_validate_against_the_pinned_schema() {
    let scratch = std::env::temp_dir().join(format!("beacon-schema-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch); // a stale directory may not exist
    std::fs::create_dir_all(scratch.join("work")).unwrap();
    std::fs::create_dir_all(scratch.join("home")).unwrap();
    let work = scratch.join("work");
    hook(
        &scratch,
        &format!(
            r#"{{"hook_event_name":"SessionStart","source":"startup","session_id":"sess1234","cwd":{:?}}}"#,
            work.to_string_lossy()
        ),
    );
    hook(
        &scratch,
        &format!(
            r#"{{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{{"command":"git push origin main 2>&1 | tail -5"}},"session_id":"sess1234","tool_use_id":"toolu_01AbC","permission_mode":"default","cwd":{:?}}}"#,
            work.to_string_lossy()
        ),
    );
    let lines = spooled_lines(&scratch);
    let _ = std::fs::remove_dir_all(&scratch); // best-effort cleanup
    let validator = validator();
    for line in &lines {
        let errors: Vec<String> = validator.iter_errors(line).map(|e| e.to_string()).collect();
        assert!(errors.is_empty(), "{line}: {errors:?}");
    }
    let count = |name: &str| lines.iter().filter(|l| l["event"] == name).count();
    assert_eq!(count("harness.load"), 1, "{lines:?}");
    assert!(
        lines
            .iter()
            .any(|l| l["event"] == "harness.fire" && l["tool_use_id"] == "toolu_01AbC"),
        "{lines:?}"
    );
}
