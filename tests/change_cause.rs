//! `change-cause` (decisions ADR-0079, `harness.change-targets-a-counted-cause`):
//! the rule over the fix PRs merged 2026-11-21 to 2026-12-21 in greenbelay
//! and greengate, and the command's exit codes through the binary.
//!
//! The fixture (`tests/fixtures/change-cause/fix-prs.json`) was captured on
//! 2026-12-21 with `gh pr list --search merged:2026-11-21..2026-12-21` and
//! keeps each PR's title, changed paths and the `Cause:`/`Target:`/`Exempt:`
//! lines found in its body and plans. Each row's `expected` was labelled by
//! hand, not by `judge`; a changed row needs a stated reason in the PR.

use greenbelay_process::change_cause::{judge, Verdict};
use serde_json::Value;
use std::io::Write as _;
use std::process::{Command, Stdio};

fn rows() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/change-cause/fix-prs.json"
    ))
    .expect("the fixture");
    serde_json::from_str(&text).expect("json")
}

fn strings(array: &Value) -> Vec<&str> {
    array
        .as_array()
        .expect("array")
        .iter()
        .map(|s| s.as_str().expect("str"))
        .collect()
}

#[test]
fn every_row_gets_its_hand_labelled_verdict() {
    let mut counts = std::collections::BTreeMap::<&str, usize>::new();
    for row in rows() {
        let lines =
            strings(&row["body_lines"]).join("\n") + "\n" + &strings(&row["plan_lines"]).join("\n");
        let verdict = judge(
            row["title"].as_str().unwrap(),
            &lines,
            &[],
            &strings(&row["paths"]),
        );
        assert_eq!(
            verdict.word(),
            row["expected"].as_str().unwrap(),
            "{} #{}: {}",
            row["repo"],
            row["number"],
            row["title"]
        );
        *counts.entry(verdict.word()).or_default() += 1;
    }
    // 112 fix PRs: 31 touch a harness part and none names a cause.
    assert_eq!(counts.get("refused"), Some(&31));
    assert_eq!(counts.get("not-harness"), Some(&81));
    assert_eq!(
        counts.get("exempt-by-type"),
        None,
        "the fixture holds fixes only"
    );
    assert_eq!(counts.values().sum::<usize>(), 112);
}

#[test]
fn a_hand_read_of_the_refusals_finds_two_false_positives() {
    let refused: Vec<Value> = rows()
        .into_iter()
        .filter(|row| {
            judge(
                row["title"].as_str().unwrap(),
                "",
                &[],
                &strings(&row["paths"]),
            )
            .refused()
        })
        .collect();
    let fp = refused
        .iter()
        .filter(|row| row["false_positive"] == true)
        .count();
    // A generated-block text fix and a plugin version bump: 2 of 31, under the
    // one-fifth bar before the check is wired anywhere.
    assert_eq!((fp, refused.len()), (2, 31));
}

#[test]
fn the_same_fixes_with_both_lines_or_an_exemption_pass() {
    for row in rows().iter().filter(|row| row["expected"] == "refused") {
        let (title, paths) = (row["title"].as_str().unwrap(), strings(&row["paths"]));
        let both = "Cause: c\nTarget: t";
        assert_eq!(judge(title, both, &[], &paths), Verdict::Named);
        assert_eq!(judge(title, "", &[both], &paths), Verdict::Named);
        assert!(matches!(
            judge(title, "Exempt: guidance", &[], &paths),
            Verdict::Exempt(_)
        ));
    }
}

/// The binary pointed at scratch config, state and git config, so no test
/// touches the real home of whoever runs it (tests/spawn_isolation.rs).
fn isolated_binary() -> Command {
    // The scratch home is left to the temp cleaner: a leftover is harmless.
    let scratch = std::env::temp_dir().join(format!("greenbelay-cc-home-{}", std::process::id()));
    let mut command = Command::new(env!("CARGO_BIN_EXE_greenbelay"));
    command
        .env("CLAUDE_CONFIG_DIR", scratch.join("config"))
        .env("XDG_STATE_HOME", scratch.join("state"))
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1");
    command
}

fn run(args: &[&str], stdin: Option<&str>) -> (i32, String, String) {
    let mut command = isolated_binary();
    command
        .arg("change-cause")
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command.stdin(if stdin.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    });
    let mut child = command.spawn().expect("spawn");
    if let Some(s) = stdin {
        child.stdin.take().unwrap().write_all(s.as_bytes()).unwrap();
    }
    let output = child.wait_with_output().expect("wait");
    (
        output.status.code().expect("exit code"),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

const HOOK: &str = "crates/greenbelay-guard/src/rules/pipe_to_tail.rs";

#[test]
fn exit_codes_through_the_binary() {
    let (code, out, err) = run(&["--title", "fix: x", "--path", HOOK], None);
    assert_eq!(code, 1);
    assert!(out.is_empty());
    assert!(
        err.contains("Cause:") && err.contains("Target:") && err.contains(HOOK),
        "{err}"
    );
    assert!(err.contains("Then rerun:"), "{err}");

    let (code, out, _) = run(
        &["--title", "fix: x", "--path", HOOK, "--body-file", "-"],
        Some("Cause: a\nTarget: b\n"),
    );
    assert_eq!(
        (code, out.trim()),
        (0, "greenbelay: change-cause: ok (named)")
    );

    let (code, out, _) = run(
        &[
            "--title",
            "fix: x",
            "--path",
            HOOK,
            "--body-file",
            "-",
            "--json",
        ],
        Some("Exempt: a rename"),
    );
    assert_eq!(code, 0);
    let json: Value = serde_json::from_str(&out).expect("json on stdout");
    assert_eq!(
        (json["verdict"].as_str(), json["exempt_reason"].as_str()),
        (Some("exempt"), Some("a rename"))
    );

    let (code, out, _) = run(
        &["--title", "fix: x", "--path", "src/main.rs", "--quiet"],
        None,
    );
    assert_eq!((code, out.as_str()), (0, ""));

    // Usage: no title; --base with --path; no paths.
    for args in [
        &["--path", HOOK][..],
        &["--title", "fix: x", "--base", "origin/main", "--path", HOOK],
        &[
            "--title",
            "fix: x",
            "--base",
            "origin/main",
            "--plan-file",
            "p.md",
        ],
        &["--title", "fix: x"],
    ] {
        assert_eq!(run(args, None).0, 2, "{args:?}");
    }
    // An unreadable body is an I/O failure, never 0.
    let (code, _, err) = run(
        &[
            "--title",
            "fix: x",
            "--path",
            HOOK,
            "--body-file",
            "/no/such/file",
        ],
        None,
    );
    assert_eq!(code, 3);
    assert!(err.contains("error:"), "{err}");
}

fn git(dir: &std::path::Path, args: &[&str]) {
    let st = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .status()
        .expect("git");
    assert!(st.success(), "git {args:?}");
}

#[test]
fn base_reads_the_diff_and_fails_closed() {
    let dir = std::env::temp_dir().join(format!("greenbelay-cc-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir); // absent on a first run
    std::fs::create_dir_all(dir.join("hooks")).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    for a in [
        ["config", "user.email", "a@b"],
        ["config", "user.name", "a"],
        ["config", "commit.gpgsign", "false"],
    ] {
        git(&dir, &a);
    }
    std::fs::write(dir.join("hooks/pre.sh"), "echo 1\n").unwrap();
    std::fs::create_dir_all(dir.join("docs/plans")).unwrap();
    std::fs::write(dir.join("docs/plans/gone.md"), "old\n").unwrap();
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-q", "-m", "init", "--no-verify"]);
    git(&dir, &["checkout", "-q", "-b", "work"]);
    // A rename out of hooks/ is still a changed harness path (--no-renames),
    // and a newline in a path does not split it.
    std::fs::rename(dir.join("hooks/pre.sh"), dir.join("moved.sh")).unwrap();
    // Windows forbids a newline in a file name.
    if cfg!(unix) {
        std::fs::write(dir.join("hooks/odd\nname"), "x").unwrap();
    }
    std::fs::remove_file(dir.join("docs/plans/gone.md")).unwrap();
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "work", "--no-verify"]);
    // `/dev/null` does not exist on Windows: an empty body file does.
    let empty_body = dir
        .join("..")
        .join(format!("greenbelay-cc-empty-{}", std::process::id()));
    std::fs::write(&empty_body, "").unwrap();
    let out = isolated_binary()
        .current_dir(&dir)
        .args([
            "change-cause",
            "--title",
            "fix: x",
            "--base",
            "main",
            "--json",
            "--body-file",
            empty_body.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    if cfg!(unix) {
        // A split on the newline would list `hooks/odd`, git's quoting a
        // quoted name: only the NUL-split reads one path.
        let json: Value = serde_json::from_slice(&out.stdout).expect("json");
        assert_eq!(
            json["paths"],
            serde_json::json!(["hooks/odd\nname", "hooks/pre.sh"]),
            "{json}"
        );
    }
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    // A plan landed by the change names the labels: read from a subdirectory
    // (git lists root-relative paths), and the deleted plan is not read.
    std::fs::write(
        dir.join("docs/plans/new.md"),
        "Cause: pipe-to-tail\nTarget: 5 to 2\n",
    )
    .unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "plan", "--no-verify"]);
    let named = isolated_binary()
        .current_dir(dir.join("sub"))
        .args(["change-cause", "--title", "fix: x", "--base", "main"])
        .output()
        .unwrap();
    assert_eq!(
        named.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&named.stderr)
    );
    let missing = isolated_binary()
        .current_dir(&dir)
        .args(["change-cause", "--title", "fix: x", "--base", "nosuchref"])
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("git fetch"));
    let _ = std::fs::remove_dir_all(&dir); // a leftover directory is harmless
}
