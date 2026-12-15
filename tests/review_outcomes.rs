//! `amont-agent plan-review record`, end to end through the real binary.
//!
//! The transcripts are built here in the shapes measured on real sessions
//! (2026-10-11): a foreground `Agent` result carries `agentId`,
//! `resolvedModel`, `totalTokens` and `totalDurationMs`; a background launch
//! carries `status: async_launched`, `agentId` and `resolvedModel`, and its
//! task notification carries `<task-id>` and a `<usage>` block.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The hook's lock-budget override (`review_outcomes::hook_lock_budget`).
const LOCK_BUDGET_VAR: &str = "GREENBELAY_HOOK_LOCK_BUDGET_MS";

const BODY: &str = "# Plan\n\n## Review panel\n\n👉 Decide: none\n\n## Context\n\nThe work.\n";

struct World {
    root: PathBuf,
    plan: PathBuf,
    lines: Vec<String>,
    n: u32,
}

impl World {
    fn new(name: &str) -> World {
        let root =
            std::env::temp_dir().join(format!("greenbelay-outcomes-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["claude", "plans", "repos"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        let plan = std::fs::canonicalize(root.join("plans"))
            .unwrap()
            .join("p.md");
        let mut w = World {
            root,
            plan,
            lines: Vec::new(),
            n: 0,
        };
        w.set_body(BODY);
        w
    }

    fn set_body(&mut self, body: &str) {
        std::fs::write(&self.plan, format!("{body}\n<!-- panel: repos=docs -->\n")).unwrap();
    }

    fn bin(&self) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_greenbelay"));
        c.env("CLAUDE_CONFIG_DIR", self.root.join("claude"))
            .env_remove("XDG_STATE_HOME")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GREENBELAY_PLAN_ROOT", self.root.join("repos"))
            .env_remove("GREENBELAY_OFF")
            .env_remove(LOCK_BUDGET_VAR);
        c
    }

    fn block(&self) -> String {
        let out = self
            .bin()
            .args(["plan-sha", "--block"])
            .arg(&self.plan)
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    fn launch(&mut self, agent: &str) -> String {
        self.n += 1;
        let id = format!("toolu_{}", self.n);
        self.lines.push(
            serde_json::json!({"type": "assistant", "message": {"role": "assistant", "content": [{
                "type": "tool_use", "id": id, "name": "Agent",
                "input": {"subagent_type": agent, "prompt": format!("Review.\n{}\n", self.block())}
            }]}})
            .to_string(),
        );
        id
    }

    fn result(&mut self, id: &str, tur: serde_json::Value, text: &str) {
        self.lines.push(
            serde_json::json!({"type": "user", "message": {"role": "user", "content": [{
                "type": "tool_result", "tool_use_id": id, "content": [{"type": "text", "text": text}]
            }]}, "toolUseResult": tur})
            .to_string(),
        );
    }

    /// A foreground review; `agent_id` None omits it from the result.
    fn foreground(&mut self, role: &str, agent_id: Option<&str>) {
        let agent = format!("plan-review-{role}");
        let id = self.launch(&agent);
        let mut tur = serde_json::json!({"status": "completed", "agentType": agent,
            "resolvedModel": "claude-opus-4-7", "totalTokens": 5000, "totalDurationMs": 12500});
        if let Some(a) = agent_id {
            tur["agentId"] = a.into();
        }
        self.result(&id, tur, "Verdict: Approve-With-Changes\nfine");
    }

    /// A foreground review of the plan as it is now, answering `text`.
    fn reviewed(&mut self, role: &str, agent_id: &str, text: &str) {
        let agent = format!("plan-review-{role}");
        let id = self.launch(&agent);
        let tur = serde_json::json!({"status": "completed", "agentType": agent,
            "agentId": agent_id, "resolvedModel": "claude-opus-4-7",
            "totalTokens": 5000, "totalDurationMs": 12500});
        self.result(&id, tur, text);
    }

    /// A round resumed with `SendMessage` on the plan as it is now.
    fn resume(&mut self, agent_id: &str, round: u32, answer: serde_json::Value, text: &str) {
        self.n += 1;
        let id = format!("toolu_{}", self.n);
        let message = format!("Round {round}.\n{}\n", self.block());
        self.lines.push(
            serde_json::json!({"type": "assistant", "message": {"role": "assistant", "content": [{
                "type": "tool_use", "id": id, "name": "SendMessage",
                "input": {"to": agent_id, "message": message}
            }]}})
            .to_string(),
        );
        self.result(&id, answer, "resumed");
        let note = format!(
            "<task-notification>\n<task-id>{agent_id}</task-id>\n<tool-use-id>{id}</tool-use-id>\n<status>completed</status>\n<result>{text}</result>\n<usage><subagent_tokens>900</subagent_tokens><tool_uses>1</tool_uses><duration_ms>2000</duration_ms></usage>\n</task-notification>"
        );
        self.lines.push(
            serde_json::json!({"type": "user", "origin": {"kind": "task-notification"},
                "message": {"role": "user", "content": note}})
            .to_string(),
        );
    }

    fn background(&mut self, role: &str, agent_id: &str) {
        let id = self.launch(&format!("plan-review-{role}"));
        self.result(
            &id,
            serde_json::json!({"status": "async_launched", "isAsync": true,
                "agentId": agent_id, "resolvedModel": "claude-sonnet-5-5"}),
            "launched",
        );
        let note = format!(
            "<task-notification>\n<task-id>{agent_id}</task-id>\n<tool-use-id>{id}</tool-use-id>\n<status>completed</status>\n<result>Verdict: rework. Not approve.</result>\n<usage><subagent_tokens>36170</subagent_tokens><tool_uses>13</tool_uses><duration_ms>211987</duration_ms></usage>\n</task-notification>"
        );
        self.lines.push(
            serde_json::json!({"type": "user", "origin": {"kind": "task-notification"},
                "message": {"role": "user", "content": note}})
            .to_string(),
        );
    }

    fn transcript(&self) -> PathBuf {
        let t = self.root.join("t.jsonl");
        std::fs::write(&t, self.lines.join("\n") + "\n").unwrap();
        t
    }

    fn record(&self, stdin: &str) -> std::process::Output {
        let t = self.transcript();
        self.record_with(&t, stdin)
    }

    fn record_with(&self, t: &Path, stdin: &str) -> std::process::Output {
        let mut c = self
            .bin()
            .args(["plan-review", "record"])
            .arg(&self.plan)
            .arg("--transcript")
            .arg(t)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        c.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
        c.wait_with_output().unwrap()
    }

    fn store(&self) -> PathBuf {
        self.root
            .join("claude")
            .join("greenbelay")
            .join("plan-review")
    }

    fn rows(&self) -> Vec<serde_json::Value> {
        std::fs::read_to_string(self.store().join("outcomes.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }
}

fn out(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}
fn err(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

#[test]
fn foreground_and_background_launches_both_yield_rows() {
    let mut w = World::new("both");
    w.foreground("backend", Some("agent-fg"));
    w.background("architect", "agent-bg");
    let o = w.record("");
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert!(
        err(&o).contains("wrote 2 rows (round 1, plan "),
        "{}",
        err(&o)
    );
    let rows = w.rows();
    let by = |r: &str| rows.iter().find(|x| x["role"] == r).unwrap().clone();
    let fg = by("backend");
    assert_eq!(fg["agent_id"], "agent-fg");
    assert_eq!(fg["model"], "claude-opus-4-7");
    assert_eq!(fg["tokens"], 5000);
    assert_eq!(fg["seconds"].as_f64(), Some(12.5));
    assert_eq!(fg["verdict"], "approve-with-changes");
    let bg = by("architect");
    assert_eq!(bg["agent_id"], "agent-bg");
    assert_eq!(bg["model"], "claude-sonnet-5-5");
    assert_eq!(bg["tokens"], 36170);
    assert_eq!(bg["seconds"].as_f64(), Some(211.987));
    assert_eq!(bg["verdict"], "rework");
    assert_eq!(bg["remit"], serde_json::json!(["contract", "large"]));
    assert_eq!(fg["remit"], serde_json::json!(["*"]));
}

#[test]
fn a_row_says_what_seated_its_panel() {
    let mut w = World::new("seat-source");
    let docs = w.root.join("repos").join("docs");
    std::fs::create_dir_all(&docs).unwrap();
    std::fs::write(docs.join("README.md"), "x\n").unwrap();
    for args in [
        &["init", "-q", "-b", "main", "--template=", "."][..],
        &["add", "README.md"],
        &["commit", "-qm", "c"],
    ] {
        let output = Command::new("git")
            .arg("-C")
            .arg(&docs)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
    }
    w.set_body(&format!(
        "{BODY}\n## Phases\n\n- [ ] Phase 1 — `README.md`\n"
    ));
    w.foreground("backend", Some("a1"));
    let output = w.record("");
    assert_eq!(output.status.code(), Some(0), "{}", err(&output));
    let plan = &w.rows()[0]["plan"];
    assert_eq!(plan["seat_source"], "paths", "{plan}");
    assert_eq!(plan["seat_classes"], serde_json::json!([]), "{plan}");
    assert_eq!(plan["areas"], serde_json::json!([]), "{plan}");
}

#[test]
fn a_row_has_every_field_and_the_files_are_private() {
    let mut w = World::new("shape");
    w.foreground("backend", Some("a1"));
    let o = w.record(
        r#"[{"role":"backend","severity":"high","disposition":"accepted","section":"Context"}]"#,
    );
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let rows = w.rows();
    assert_eq!(rows.len(), 1);
    let r = &rows[0];
    for k in [
        "schema",
        "recorded_at",
        "role",
        "agent_id",
        "model",
        "tokens",
        "seconds",
        "round",
        "body_sha",
        "first_round_sha",
        "plan_path",
        "plan",
        "verdict",
        "remit",
        "findings",
    ] {
        assert!(r.get(k).is_some(), "missing {k}: {r}");
    }
    assert_eq!(r["schema"], "greenbelay-review-outcome-v1");
    assert_eq!(r["round"], 1);
    assert_eq!(r["body_sha"], r["first_round_sha"]);
    assert_eq!(r["plan_path"], w.plan.to_string_lossy().as_ref());
    for k in [
        "areas",
        "repos",
        "body_lines",
        "seat_source",
        "seat_classes",
    ] {
        assert!(r["plan"].get(k).is_some(), "plan.{k}");
    }
    assert_eq!(r["plan"]["repos"], serde_json::json!(["docs"]));
    // `repos=docs` is not a repository here: nothing seated, nothing guessed.
    assert_eq!(r["plan"]["seat_source"], serde_json::Value::Null);
    assert_eq!(r["findings"][0]["section"], "Context");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&w.store()), 0o700);
        assert_eq!(mode(&w.store().join("bodies")), 0o700);
        assert_eq!(mode(&w.store().join("outcomes.jsonl")), 0o600);
    }
}

#[test]
fn a_second_run_writes_nothing() {
    let mut w = World::new("again");
    w.foreground("backend", Some("a1"));
    assert_eq!(w.record("[]").status.code(), Some(0));
    let o = w.record("[]");
    assert_eq!(o.status.code(), Some(0));
    assert!(
        err(&o).contains("already recorded round 1 of "),
        "{}",
        err(&o)
    );
    assert!(err(&o).contains("; nothing written\n"));
    assert_eq!(w.rows().len(), 1);
}

// The lock is an flock; Windows has none yet (see `lock` in
// src/review_outcomes.rs).
#[cfg(unix)]
#[test]
fn concurrent_records_write_one_row_per_reviewer() {
    let mut w = World::new("race");
    for (i, r) in ["backend", "architect", "po"].iter().enumerate() {
        w.foreground(r, Some(&format!("a{i}")));
    }
    let t = w.transcript();
    let kids: Vec<_> = (0..6)
        .map(|_| {
            w.bin()
                .args(["plan-review", "record"])
                .arg(&w.plan)
                .arg("--transcript")
                .arg(&t)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    for k in kids {
        let o = k.wait_with_output().unwrap();
        assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    }
    assert_eq!(w.rows().len(), 3);
}

#[test]
fn the_body_is_saved_once() {
    let mut w = World::new("body");
    w.foreground("backend", Some("a1"));
    assert_eq!(w.record("[]").status.code(), Some(0));
    let sha = w.rows()[0]["body_sha"].as_str().unwrap().to_string();
    let saved = w.store().join("bodies").join(format!("{sha}.md"));
    assert_eq!(
        std::fs::read_to_string(&saved).unwrap(),
        std::fs::read_to_string(&w.plan).unwrap()
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&saved).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    std::fs::write(&saved, "marker").unwrap();
    w.foreground("architect", Some("a2"));
    assert_eq!(w.record("[]").status.code(), Some(0));
    assert_eq!(std::fs::read_to_string(&saved).unwrap(), "marker");
}

#[test]
fn a_changed_plan_body_is_not_saved() {
    let mut w = World::new("changed");
    w.foreground("backend", Some("a1"));
    let t = w.transcript();
    w.set_body(&format!("{BODY}\nAnd more words.\n"));
    let o = w.record_with(&t, "[]");
    assert_eq!(o.status.code(), Some(0));
    assert!(
        err(&o).contains("plan text of round 1 not saved: the plan changed since it was reviewed")
    );
    assert_eq!(
        std::fs::read_dir(w.store().join("bodies")).unwrap().count(),
        0
    );
}

#[test]
fn a_launch_without_an_agent_id_is_reported_after_the_rest_are_written() {
    let mut w = World::new("noid");
    w.foreground("backend", Some("a1"));
    w.foreground("architect", None);
    let o = w.record("[]");
    assert_eq!(o.status.code(), Some(1));
    assert!(
        err(&o).contains("greenbelay: no agent id for architect in "),
        "{}",
        err(&o)
    );
    let rows = w.rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["role"], "backend");
}

#[test]
fn bad_stdin_is_a_usage_error() {
    let mut w = World::new("stdin");
    w.foreground("backend", Some("a1"));
    for bad in [
        "{",
        r#"{"role":"x"}"#,
        r#"[{"role":"backend","severity":"urgent","disposition":"accepted"}]"#,
        r#"[{"role":"backend","severity":"low","disposition":"maybe"}]"#,
    ] {
        let o = w.record(bad);
        assert_eq!(o.status.code(), Some(2), "{bad}: {}", err(&o));
        assert!(!err(&o).is_empty());
    }
    assert!(w.rows().is_empty());
}

#[test]
fn rounds_follow_the_order_bodies_first_appear() {
    let mut w = World::new("rounds");
    w.foreground("backend", Some("a1"));
    w.foreground("architect", Some("a2"));
    w.set_body(&format!("{BODY}\nRevised.\n"));
    w.foreground("backend", Some("a3"));
    let f = r#"[
        {"role":"backend","severity":"low","disposition":"rejected"},
        {"role":"architect","severity":"high","disposition":"decision"}
    ]"#;
    let o = w.record(f);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let said = format!(
        "wrote 3 rows (round 1: 2; round 2: 1; last plan {})",
        sha12(&w, "a3")
    );
    assert!(err(&o).lines().any(|l| l == said), "{}", err(&o));
    let rows = w.rows();
    let row = |id: &str| rows.iter().find(|r| r["agent_id"] == id).unwrap().clone();
    assert_eq!(row("a1")["round"], 1);
    assert_eq!(row("a2")["round"], 1);
    assert_eq!(row("a3")["round"], 2);
    assert_eq!(row("a1")["first_round_sha"], row("a3")["first_round_sha"]);
    assert_ne!(row("a1")["body_sha"], row("a3")["body_sha"]);
    assert_eq!(row("a1")["findings"], serde_json::json!([]));
    assert_eq!(row("a2")["findings"], serde_json::json!([]));
    assert_eq!(row("a3")["findings"].as_array().unwrap().len(), 1);
    assert_eq!(row("a3")["findings"][0]["disposition"], "rejected");
}

#[test]
fn help_and_usage() {
    let w = World::new("help");
    let o = w
        .bin()
        .args(["plan-review", "record", "--help"])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0));
    assert!(out(&o).contains("usage: greenbelay plan-review record"));
    let o = w.bin().args(["plan-review", "--help"]).output().unwrap();
    assert_eq!(o.status.code(), Some(0));
    let o = w
        .bin()
        .args(["plan-review", "record"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2));
}

#[test]
fn discovery_finds_the_transcript_that_reviewed_the_plan() {
    let mut w = World::new("discover");
    w.foreground("backend", Some("a1"));
    let proj = w.root.join("claude").join("projects").join("p");
    std::fs::create_dir_all(&proj).unwrap();
    std::fs::write(proj.join("s.jsonl"), w.lines.join("\n") + "\n").unwrap();
    let mut c = w
        .bin()
        .args(["plan-review", "record"])
        .arg(&w.plan)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(c.status.code(), Some(0), "{}", err(&c));
    assert_eq!(w.rows().len(), 1);
    std::fs::remove_dir_all(w.root.join("claude").join("projects")).unwrap();
    c = w
        .bin()
        .args(["plan-review", "record"])
        .arg(&w.plan)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(c.status.code(), Some(1));
    assert!(err(&c).contains(&*w.plan.to_string_lossy()));
}

#[test]
fn discovery_prefers_the_session_that_reviewed_the_current_body() {
    // An older session that reviewed an earlier body is still being written
    // to, so its mtime is the newest; the review of the current body wins.
    let mut old = World::new("discover-body");
    old.foreground("backend", Some("stale"));
    let old_lines = old.lines.clone();
    old.lines.clear();
    old.set_body(&format!("{BODY}\nRevised.\n"));
    old.foreground("backend", Some("current"));
    let proj = old.root.join("claude").join("projects").join("p");
    std::fs::create_dir_all(&proj).unwrap();
    std::fs::write(proj.join("new.jsonl"), old.lines.join("\n") + "\n").unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    std::fs::write(proj.join("long.jsonl"), old_lines.join("\n") + "\n").unwrap();
    let o = old
        .bin()
        .args(["plan-review", "record"])
        .arg(&old.plan)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let ids: Vec<_> = old.rows().iter().map(|r| r["agent_id"].clone()).collect();
    assert_eq!(ids, vec![serde_json::json!("current")]);
}

#[test]
fn findings_go_to_the_highest_round_this_call_writes() {
    // Round 2's reviewer is already on record; this call writes a round-1
    // reviewer alone, and the merge's findings belong to it.
    let mut w = World::new("attach");
    w.foreground("architect", Some("a1"));
    w.set_body(&format!("{BODY}\nRevised.\n"));
    w.foreground("backend", Some("a2"));
    let first = w.lines.clone();
    w.lines = first[2..].to_vec();
    assert_eq!(w.record("[]").status.code(), Some(0));
    w.lines = first;
    let o = w.record(r#"[{"role":"architect","severity":"high","disposition":"accepted"}]"#);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let rows = w.rows();
    let a1 = rows.iter().find(|r| r["agent_id"] == "a1").unwrap();
    assert_eq!(a1["findings"].as_array().unwrap().len(), 1);
}

#[test]
fn a_row_describes_the_body_its_reviewer_read() {
    let mut w = World::new("features");
    w.foreground("backend", Some("a1"));
    w.foreground("architect", Some("a2"));
    let all = w.lines.clone();
    w.lines = all[..2].to_vec();
    assert_eq!(w.record("[]").status.code(), Some(0));
    w.lines = all;
    w.set_body(&format!("{BODY}\nOne.\nTwo.\nThree.\n"));
    assert_eq!(w.record("[]").status.code(), Some(0));
    let rows = w.rows();
    let lines =
        |id: &str| rows.iter().find(|r| r["agent_id"] == id).unwrap()["plan"]["body_lines"].clone();
    assert_eq!(lines("a1"), lines("a2"));
}

#[test]
fn bodies_older_than_90_days_are_pruned() {
    let mut w = World::new("prune");
    w.foreground("backend", Some("a1"));
    let bodies = w.store().join("bodies");
    std::fs::create_dir_all(&bodies).unwrap();
    let old = bodies.join("old.md");
    std::fs::write(&old, "old").unwrap();
    let f = std::fs::File::options().write(true).open(&old).unwrap();
    f.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(91 * 86_400))
        .unwrap();
    drop(f);
    assert_eq!(w.record("[]").status.code(), Some(0));
    assert!(!old.exists(), "a 91-day-old body is pruned");
    let kept: Vec<_> = std::fs::read_dir(&bodies).unwrap().collect();
    assert_eq!(kept.len(), 1, "the body this call saved stays");
}

#[test]
fn round_one_is_the_first_body_on_record_across_sessions() {
    let mut w = World::new("first-round");
    w.foreground("backend", Some("a1"));
    assert_eq!(w.record("[]").status.code(), Some(0));
    let first = w.rows()[0]["body_sha"].clone();
    // A new session reviews the revised body; its transcript has no round 1.
    w.lines.clear();
    w.set_body(&format!("{BODY}\nRevised.\n"));
    w.foreground("backend", Some("a2"));
    assert_eq!(w.record("[]").status.code(), Some(0));
    let rows = w.rows();
    let a2 = rows.iter().find(|r| r["agent_id"] == "a2").unwrap();
    assert_eq!(a2["first_round_sha"], first);
}

#[test]
fn an_unsaved_body_records_no_features() {
    let mut w = World::new("unsaved");
    w.foreground("backend", Some("a1"));
    w.set_body(&format!("{BODY}\nRevised.\n"));
    assert_eq!(w.record("[]").status.code(), Some(0));
    assert_eq!(w.rows()[0]["plan"], serde_json::Value::Null);
}

#[test]
fn transcript_takes_the_equals_form_and_double_dash_ends_options() {
    let mut w = World::new("posix");
    w.foreground("backend", Some("a1"));
    let t = w.transcript();
    let o = w
        .bin()
        .args(["plan-review", "record"])
        .arg(format!("--transcript={}", t.display()))
        .arg("--")
        .arg(&w.plan)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert_eq!(out(&o), "", "the status line is talk, on stderr");
    assert_eq!(w.rows().len(), 1);
}

#[test]
fn every_id_missing_says_no_rows_not_already_recorded() {
    let mut w = World::new("all-missing");
    w.foreground("backend", None);
    let o = w.record("[]");
    assert_eq!(o.status.code(), Some(1));
    assert!(
        err(&o).contains("no rows written for round 1"),
        "{}",
        err(&o)
    );
    assert!(!err(&o).contains("already recorded"));
}

#[test]
fn the_last_transcript_flag_wins() {
    let mut w = World::new("last-wins");
    w.foreground("backend", Some("a1"));
    let t = w.transcript();
    let o = w
        .bin()
        .args(["plan-review", "record"])
        .arg("--transcript=/nonexistent/first.jsonl")
        .arg("--transcript")
        .arg(&t)
        .arg(&w.plan)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert_eq!(w.rows().len(), 1);
}

const TWO: &str = "Verdict: approve-with-changes\n\n**Findings:**\n1. [high] A. Edit: x.\n2. [low] B.\n3. bad line\n\n**Patches:**\n";

#[test]
fn stdin_findings_win_for_their_role_and_the_rest_are_parsed() {
    let mut w = World::new("parsed");
    w.reviewed("backend", "ag-b", TWO);
    w.reviewed("architect", "ag-a", TWO);
    let o = w.record(r#"[{"role":"backend","severity":"blocking","disposition":"rejected"}]"#);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let rows = w.rows();
    let by = |r: &str| rows.iter().find(|x| x["role"] == r).unwrap().clone();
    let b = by("backend");
    assert_eq!(b["findings"].as_array().unwrap().len(), 1);
    assert_eq!(b["findings"][0]["disposition"], "rejected");
    assert!(b.get("findings_unparsed").is_none());
    let a = by("architect");
    assert_eq!(
        a["findings"],
        serde_json::json!([{"n": 1, "severity": "high"}, {"n": 2, "severity": "low"}])
    );
    assert_eq!(a["findings_unparsed"], 1);
}

#[test]
fn a_resumed_round_on_a_changed_body_gets_its_own_row() {
    let mut w = World::new("resume-changed");
    w.reviewed("backend", "ag-b", TWO);
    w.set_body(&format!("{BODY}\nMore.\n"));
    w.resume(
        "ag-b",
        2,
        serde_json::json!({"resumedAgentId": "ag-b"}),
        TWO,
    );
    let o = w.record("");
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let rows = w.rows();
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(rows[0]["round"], 1);
    assert_eq!(rows[1]["round"], 2);
    assert_ne!(rows[0]["body_sha"], rows[1]["body_sha"]);
}

#[test]
fn a_twice_resumed_reviewer_gets_a_row_for_the_revived_only_third_round() {
    let mut w = World::new("resume-twice");
    w.reviewed("backend", "ag-b", TWO);
    w.set_body(&format!("{BODY}\nB.\n"));
    let first = serde_json::json!({"resumedAgentId": "ag-b", "revivedAgentId": "ag-b"});
    w.resume("ag-b", 2, first, TWO);
    w.set_body(&format!("{BODY}\nC.\n"));
    w.resume(
        "ag-b",
        3,
        serde_json::json!({"revivedAgentId": "ag-b"}),
        TWO,
    );
    let o = w.record("");
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let rows = w.rows();
    assert_eq!(rows.len(), 3, "{rows:?}");
    assert_eq!(rounds(&w), [1, 2, 3]);
    assert!(rows.iter().all(|r| r["agent_id"] == "ag-b"), "{rows:?}");
    assert_ne!(rows[0]["body_sha"], rows[1]["body_sha"]);
    assert_ne!(rows[1]["body_sha"], rows[2]["body_sha"]);
    assert_ne!(rows[0]["body_sha"], rows[2]["body_sha"]);
    assert!(err(&o).contains("body 3 after round 2"), "{}", err(&o));
}

#[test]
fn a_revived_answer_naming_another_agent_records_no_third_round() {
    let mut w = World::new("resume-twice-other");
    w.reviewed("backend", "ag-b", TWO);
    w.set_body(&format!("{BODY}\nB.\n"));
    let first = serde_json::json!({"resumedAgentId": "ag-b", "revivedAgentId": "ag-b"});
    w.resume("ag-b", 2, first, TWO);
    w.set_body(&format!("{BODY}\nC.\n"));
    w.resume(
        "ag-b",
        3,
        serde_json::json!({"revivedAgentId": "ag-other"}),
        TWO,
    );
    let o = w.record("");
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let rows = w.rows();
    assert_eq!(rounds(&w), [1, 2], "{rows:?}");
    assert!(rows.iter().all(|r| r["agent_id"] == "ag-b"), "{rows:?}");
    assert!(!err(&o).contains("round 3"), "{}", err(&o));
    assert!(!err(&o).contains("body 3"), "{}", err(&o));
}

#[test]
fn a_resumed_round_on_an_unchanged_body_writes_nothing_more() {
    let mut w = World::new("resume-same");
    w.reviewed("backend", "ag-b", TWO);
    w.resume(
        "ag-b",
        2,
        serde_json::json!({"resumedAgentId": "ag-b"}),
        TWO,
    );
    let o = w.record("");
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert_eq!(w.rows().len(), 1);
}

#[test]
fn stdin_for_a_recorded_reviewer_appends_disposition_rows_only() {
    let mut w = World::new("disposition");
    w.reviewed("backend", "ag-b", TWO);
    assert_eq!(w.record("").status.code(), Some(0));
    let o = w.record(
        r#"[{"role":"backend","n":1,"severity":"high","disposition":"accepted"},{"role":"backend","n":2,"severity":"low","disposition":"rejected"}]"#,
    );
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let rows = w.rows();
    assert_eq!(rows.len(), 3, "{rows:?}");
    assert_eq!(rows[0]["schema"], "greenbelay-review-outcome-v1");
    for (r, n, d) in [(&rows[1], 1, "accepted"), (&rows[2], 2, "rejected")] {
        assert_eq!(r["schema"], "greenbelay-review-disposition-v1");
        assert_eq!(r["agent_id"], "ag-b");
        assert_eq!(r["body_sha"], rows[0]["body_sha"]);
        assert_eq!(r["role"], "backend");
        assert_eq!(r["n"], n);
        assert_eq!(r["disposition"], d);
    }
}

// --- the PostToolUse ExitPlanMode hook ---------------------------------

const REVIEW: &str =
    "Verdict: approve-with-changes\nFindings:\n1. [high] A. Edit: x.\n2. [low] B.\n";

impl World {
    fn payload(&self, transcript: &Path, approved: bool) -> String {
        let response = if approved {
            serde_json::json!({"plan": "p", "isAgent": false, "filePath": self.plan})
        } else {
            serde_json::json!("The user doesn't want to proceed")
        };
        serde_json::json!({
            "hook_event_name": "PostToolUse", "tool_name": "ExitPlanMode",
            "session_id": "sess1234", "transcript_path": transcript,
            "tool_input": {"planFilePath": self.plan}, "tool_response": response,
        })
        .to_string()
    }

    fn hook(&self, payload: &str) -> std::process::Output {
        self.hook_with(self.bin(), payload)
    }

    /// The hook on a command the caller has built, for an env of its own.
    fn hook_with(&self, mut cmd: Command, payload: &str) -> std::process::Output {
        let mut c = cmd
            .arg("hook")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        c.stdin
            .take()
            .unwrap()
            .write_all(payload.as_bytes())
            .unwrap();
        c.wait_with_output().unwrap()
    }

    fn journal(&self) -> String {
        std::fs::read_to_string(self.root.join("claude/greenbelay/journal.log")).unwrap_or_default()
    }
}

#[test]
fn the_exit_plan_hook_records_once_on_approval_and_on_rejection() {
    let mut w = World::new("hook");
    w.reviewed("backend", "agent-1", REVIEW);
    let t = w.transcript();
    let o = w.hook(&w.payload(&t, true));
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert_eq!(out(&o), "");
    let rows = w.rows();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["findings"].as_array().unwrap().len(), 2);
    // The same payload, and a rejection of the same plan, write nothing more.
    assert_eq!(w.hook(&w.payload(&t, true)).status.code(), Some(0));
    assert_eq!(w.hook(&w.payload(&t, false)).status.code(), Some(0));
    assert_eq!(w.rows().len(), 1);
    assert!(
        !w.journal().contains("plan-review-record"),
        "{}",
        w.journal()
    );

    // A rejection alone records too.
    let mut r = World::new("hook-reject");
    r.reviewed("backend", "agent-1", REVIEW);
    let t = r.transcript();
    assert_eq!(r.hook(&r.payload(&t, false)).status.code(), Some(0));
    assert_eq!(r.rows().len(), 1);
}

#[test]
fn an_unreadable_transcript_is_journalled_and_the_hook_stays_silent() {
    let w = World::new("hook-bad");
    let missing = w.root.join("nope.jsonl");
    let o = w.hook(&w.payload(&missing, true));
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(out(&o), "");
    assert!(w.rows().is_empty());
    let j = w.journal();
    assert_eq!(j.matches("plan-review-record").count(), 1, "{j}");
    assert!(j.contains("error"), "{j}");
}

#[cfg(unix)]
#[test]
fn a_held_ledger_lock_makes_the_hook_journal_one_skip_within_the_budget() {
    use std::os::unix::io::AsRawFd;
    extern "C" {
        fn flock(fd: i32, op: i32) -> i32;
    }
    let mut w = World::new("hook-lock");
    w.reviewed("backend", "agent-1", REVIEW);
    let t = w.transcript();
    std::fs::create_dir_all(w.store()).unwrap();
    let held = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(w.store().join("outcomes.jsonl.lock"))
        .unwrap();
    assert_eq!(unsafe { flock(held.as_raw_fd(), 2) }, 0);

    // The budget is pinned short, so process start on a loaded host has
    // 1.8 s of slack under the shipped 2 s budget (follow-ups t14).
    let mut cmd = w.bin();
    cmd.env(LOCK_BUDGET_VAR, "200");
    let start = std::time::Instant::now();
    let o = w.hook_with(cmd, &w.payload(&t, true));
    let took = start.elapsed();
    println!("took={}", took.as_millis());
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert!(took >= std::time::Duration::from_millis(200), "{took:?}");
    assert!(took < std::time::Duration::from_secs(2), "{took:?}");
    assert!(w.rows().is_empty());
    let j = w.journal();
    assert_eq!(j.matches("plan-review-record").count(), 1, "{j}");
    assert!(j.contains("skipped"), "{j}");

    // stats lists the plan, and a manual record catches up.
    let stats = |w: &World| {
        let o = w.bin().args(["plan-review", "stats"]).output().unwrap();
        out(&o)
    };
    assert!(stats(&w).contains("record-skipped"), "{}", stats(&w));
    drop(held);
    assert_eq!(w.record("").status.code(), Some(0));
    assert!(!stats(&w).contains("record-skipped"), "{}", stats(&w));
}

#[cfg(unix)]
#[test]
fn record_on_a_held_ledger_exits_within_the_budget_naming_the_lock() {
    use std::os::unix::io::AsRawFd;
    extern "C" {
        fn flock(fd: i32, op: i32) -> i32;
    }
    let mut w = World::new("record-lock");
    w.reviewed("backend", "agent-1", REVIEW);
    std::fs::create_dir_all(w.store()).unwrap();
    let held = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(w.store().join("outcomes.jsonl.lock"))
        .unwrap();
    assert_eq!(unsafe { flock(held.as_raw_fd(), 2) }, 0);

    let transcript = w.transcript();
    let start = std::time::Instant::now();
    let o = w
        .bin()
        .env("GREENBELAY_RECORD_LOCK_BUDGET_MS", "200")
        .args(["plan-review", "record"])
        .arg(&w.plan)
        .arg("--transcript")
        .arg(&transcript)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(start.elapsed() < std::time::Duration::from_secs(5));
    assert_eq!(o.status.code(), Some(1), "{}", err(&o));
    assert!(err(&o).contains("outcomes.jsonl.lock"), "{}", err(&o));
    assert!(err(&o).contains("nothing was recorded"), "{}", err(&o));
    assert!(err(&o).contains("no holder recorded"), "{}", err(&o));
    assert_eq!(out(&o), "");
    assert!(w.rows().is_empty());

    // A stale holder file is named as the last recorded holder.
    std::fs::write(w.store().join("outcomes.jsonl.lock.holder"), "424242\n").unwrap();
    let o = w
        .bin()
        .env("GREENBELAY_RECORD_LOCK_BUDGET_MS", "100")
        .args(["plan-review", "record"])
        .arg(&w.plan)
        .arg("--transcript")
        .arg(&transcript)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(1), "{}", err(&o));
    assert!(err(&o).contains("424242"), "{}", err(&o));

    drop(held);
    assert_eq!(w.record("").status.code(), Some(0));
    assert!(!w.rows().is_empty());
    assert!(!w.store().join("outcomes.jsonl.lock.holder").exists());
}

const PLAN_ID: &str = "p-01M7FVXGP6XFZ6EEK02527AQE2";
const OTHER_PLAN_ID: &str = "p-01M9BB91F8DX5FYDQ61NDNB8E3";

fn ids_dir(w: &World) -> PathBuf {
    w.root.join("claude/greenbelay/plan-review/ids")
}

#[test]
fn plan_sha_block_maps_the_body_of_a_plan_with_a_live_id() {
    let w = World::new("plan-sha-id");
    let text = format!("---\nplan-id: {PLAN_ID}\n---\n{BODY}\n<!-- panel: repos=docs -->\n");
    std::fs::write(&w.plan, &text).unwrap();
    let plain = w.bin().arg("plan-sha").arg(&w.plan).output().unwrap();
    assert!(plain.status.success());
    let sha = String::from_utf8(plain.stdout).unwrap().trim().to_string();
    let block = w.block();
    assert!(block.contains(&sha), "{block}");
    let record = std::fs::read_to_string(ids_dir(&w).join(format!("{sha}.json"))).unwrap();
    let v: serde_json::Value = serde_json::from_str(&record).unwrap();
    assert_eq!(v["plan_id"], PLAN_ID);
    assert_eq!(v["body_sha"], sha.as_str());
}

#[test]
fn plan_sha_on_a_plan_without_an_id_writes_no_map_entry() {
    let w = World::new("plan-sha-no-id");
    let out = w.bin().arg("plan-sha").arg(&w.plan).output().unwrap();
    assert!(out.status.success());
    assert!(!ids_dir(&w).exists());
}

/// Writes `lines` as the side transcript of session `sess` in project `proj`
/// (`projects/<proj>/<sess>/subagents/agent-x.jsonl`), the place a programme
/// ticket agent's own transcript lives, and returns its path.
fn side_file(w: &World, proj: &str, sess: &str, lines: &[String]) -> PathBuf {
    let dir = w
        .root
        .join("claude/projects")
        .join(proj)
        .join(sess)
        .join("subagents");
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("agent-x.jsonl");
    std::fs::write(&f, lines.join("\n") + "\n").unwrap();
    f
}

fn discover(w: &World) -> std::process::Output {
    w.bin()
        .args(["plan-review", "record"])
        .arg(&w.plan)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

#[test]
fn discovery_finds_a_reviewer_in_a_side_transcript() {
    let mut w = World::new("side-found");
    w.foreground("backend", Some("a1"));
    side_file(&w, "p", "sess", &w.lines);
    let o = discover(&w);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert_eq!(w.rows().len(), 1);
}

#[test]
fn a_side_file_that_reviewed_another_plan_is_not_picked() {
    let mut other = World::new("side-other");
    other.foreground("backend", Some("a1"));
    let w = World::new("side-mine");
    side_file(&w, "q", "sess", &other.lines);
    // A top-level file for the same other plan: both kinds are read and both
    // rejected by plan path.
    let top = w.root.join("claude/projects/q/top.jsonl");
    std::fs::write(&top, other.lines.join("\n") + "\n").unwrap();
    let o = discover(&w);
    assert_eq!(o.status.code(), Some(1), "{}", err(&o));
    assert!(w.rows().is_empty());
}

#[test]
fn a_current_body_side_file_beats_a_newer_top_level_file_on_a_stale_body() {
    let mut w = World::new("side-rank");
    w.foreground("backend", Some("stale"));
    let stale = w.lines.clone();
    w.lines.clear();
    w.set_body(&format!("{BODY}\nRevised.\n"));
    w.foreground("backend", Some("current"));
    let side = side_file(&w, "p", "sess", &w.lines);
    let top = w.root.join("claude/projects/p/top.jsonl");
    std::fs::write(&top, stale.join("\n") + "\n").unwrap();
    let set = |p: &Path, secs: u64| {
        let f = std::fs::File::options().write(true).open(p).unwrap();
        f.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(secs))
            .unwrap();
    };
    set(&side, 7200);
    set(&top, 60);
    let o = discover(&w);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let ids: Vec<_> = w.rows().iter().map(|r| r["agent_id"].clone()).collect();
    assert_eq!(ids, vec![serde_json::json!("current")]);
}

#[test]
fn no_match_names_the_searched_directory_and_the_side_layout() {
    let w = World::new("side-nomatch");
    let o = discover(&w);
    assert_eq!(o.status.code(), Some(1));
    let said = err(&o);
    let projects = w.root.join("claude").join("projects");
    assert!(said.contains(&*projects.to_string_lossy()), "{said}");
    assert!(said.contains("subagents"), "{said}");
    assert!(said.contains("--transcript"), "{said}");
    assert!(!said.contains('`'), "{said}");
}

#[cfg(unix)]
#[test]
fn an_unreadable_subagents_directory_is_named_and_skipped() {
    use std::os::unix::fs::PermissionsExt;
    let mut w = World::new("side-eacces");
    w.foreground("backend", Some("a1"));
    let proj = w.root.join("claude/projects/p");
    std::fs::create_dir_all(&proj).unwrap();
    std::fs::write(proj.join("top.jsonl"), w.lines.join("\n") + "\n").unwrap();
    let locked = proj.join("sess/subagents");
    std::fs::create_dir_all(&locked).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    // root reads through the mode: nothing to observe then.
    let readable = std::fs::read_dir(&locked).is_ok();
    let o = discover(&w);
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    if !readable {
        let said = err(&o);
        assert_eq!(said.matches("skipped").count(), 1, "{said}");
        assert!(said.contains("subagents"), "{said}");
    }
}

/// The first 12 hex digits of the body `agent_id` reviewed.
fn sha12(w: &World, agent_id: &str) -> String {
    let rows = w.rows();
    let row = rows.iter().find(|r| r["agent_id"] == agent_id).unwrap();
    row["body_sha"].as_str().unwrap()[..12].to_string()
}

fn rounds(w: &World) -> Vec<u64> {
    w.rows()
        .iter()
        .map(|r| r["round"].as_u64().unwrap())
        .collect()
}

/// Stderr without the note that the fixture's `repos=docs` seats no panel.
fn talk(o: &std::process::Output) -> String {
    err(o)
        .split_inclusive('\n')
        .filter(|l| !l.starts_with("greenbelay: the panel's seats cannot be recorded: "))
        .collect()
}

fn not_saved(label: &str) -> String {
    format!("plan text of {label} not saved: the plan changed since it was reviewed\n")
}

/// Bodies A and B reviewed by two seats each, then body C by backend alone.
fn three_bodies(name: &str) -> World {
    let mut w = World::new(name);
    w.foreground("backend", Some("a1"));
    w.foreground("architect", Some("a2"));
    w.set_body(&format!("{BODY}\nB.\n"));
    w.foreground("backend", Some("b1"));
    w.foreground("architect", Some("b2"));
    w.set_body(&format!("{BODY}\nC.\n"));
    w.foreground("backend", Some("c1"));
    w
}

/// The first 12 hex digits of the body the plan file holds now.
fn file_sha12(w: &World) -> String {
    let o = w.bin().arg("plan-sha").arg(&w.plan).output().unwrap();
    out(&o)[..12].to_string()
}

#[test]
fn a_body_past_the_second_is_never_called_a_round() {
    let mut w = three_bodies("labels");
    let body_c = file_sha12(&w);
    let first = w.record("[]");
    assert_eq!(first.status.code(), Some(0), "{}", err(&first));
    assert_eq!(
        talk(&first),
        format!(
            "{}{}wrote 5 rows (round 1: 2; round 2: 2; body 3 after round 2: 1; last plan {})\n",
            not_saved("round 1"),
            not_saved("round 2"),
            body_c
        )
    );

    w.set_body(&format!("{BODY}\nD.\n"));
    w.foreground("backend", Some("d1"));
    w.set_body(&format!("{BODY}\nChanged after the review.\n"));
    let second = w.record("[]");
    assert_eq!(second.status.code(), Some(0), "{}", err(&second));
    assert_eq!(
        talk(&second),
        format!(
            "{}wrote 1 rows (body 4 after round 2, plan {})\n",
            not_saved("body 4 after round 2"),
            sha12(&w, "d1")
        )
    );
    assert_eq!(
        talk(&w.record("[]")),
        format!(
            "already recorded body 4 after round 2 of {}; nothing written\n",
            sha12(&w, "d1")
        )
    );
    for o in [&first, &second] {
        assert!(!err(o).contains("round 3"), "{}", err(o));
    }
    assert_eq!(rounds(&w), [1, 1, 2, 2, 3, 4]);
}

#[test]
fn a_catch_up_call_counts_only_the_rows_it_appends() {
    let mut w = three_bodies("labels-catch-up");
    let all = w.lines.clone();
    w.lines = all[..2].to_vec();
    assert_eq!(w.record("[]").status.code(), Some(0));
    w.lines = all;
    let o = w.record("[]");
    let said = format!(
        "wrote 4 rows (round 1: 1; round 2: 2; body 3 after round 2: 1; last plan {})",
        sha12(&w, "c1")
    );
    assert!(err(&o).lines().any(|l| l == said), "{}", err(&o));
}

#[test]
fn no_rows_written_names_a_body_past_the_second() {
    let mut w = World::new("labels-no-rows");
    w.foreground("backend", Some("a1"));
    w.set_body(&format!("{BODY}\nB.\n"));
    w.foreground("backend", Some("b1"));
    assert_eq!(w.record("[]").status.code(), Some(0));
    w.set_body(&format!("{BODY}\nC.\n"));
    w.foreground("backend", None);
    let said = format!(
        "no rows written for body 3 after round 2 of {}",
        file_sha12(&w)
    );
    let o = w.record("[]");
    assert_eq!(o.status.code(), Some(1), "{}", err(&o));
    assert!(err(&o).lines().any(|l| l == said), "{}", err(&o));
}

/// Writes the plan with the front-matter id `id` and a body ending in `text`.
fn set_body_with_id(w: &World, id: &str, text: &str) {
    let plan = format!("---\nplan-id: {id}\n---\n{BODY}\n{text}\n<!-- panel: repos=docs -->\n");
    std::fs::write(&w.plan, plan).unwrap();
}

#[test]
fn a_plan_id_recorded_once_per_body_gets_the_same_labels() {
    let mut w = World::new("labels-by-id");
    let labels = [
        "round 1",
        "round 2",
        "body 3 after round 2",
        "body 4 after round 2",
    ];
    for (i, label) in labels.iter().enumerate() {
        // A new session each time: only the ledger knows the earlier bodies.
        w.lines.clear();
        set_body_with_id(&w, PLAN_ID, &format!("Body {i}."));
        let agent = format!("a{i}");
        w.foreground("backend", Some(&agent));
        let o = w.record("[]");
        assert_eq!(
            talk(&o),
            format!("wrote 1 rows ({label}, plan {})\n", sha12(&w, &agent))
        );
    }
    assert_eq!(rounds(&w), [1, 2, 3, 4]);
}

#[test]
fn the_last_plan_is_the_highest_body_of_the_last_written_rows_plan() {
    let mut w = World::new("labels-two-ids");
    for (i, agent) in ["a1", "b1", "c1"].iter().enumerate() {
        set_body_with_id(&w, PLAN_ID, &format!("Body {i}."));
        w.foreground("backend", Some(agent));
    }
    set_body_with_id(&w, OTHER_PLAN_ID, "Another plan.");
    w.foreground("backend", Some("other"));
    let o = w.record("[]");
    let said = format!(
        "wrote 4 rows (round 1: 2; round 2: 1; body 3 after round 2: 1; last plan {})",
        sha12(&w, "other")
    );
    assert!(err(&o).lines().any(|l| l == said), "{}", err(&o));
}

#[test]
fn the_last_plan_is_the_highest_body_even_when_an_earlier_one_is_written_last() {
    let mut w = World::new("labels-highest");
    w.foreground("backend", Some("a1"));
    w.set_body(&format!("{BODY}\nB.\n"));
    w.foreground("backend", Some("b1"));
    w.set_body(BODY);
    w.foreground("architect", Some("a2"));
    let o = w.record("[]");
    let said = format!(
        "wrote 3 rows (round 1: 2; round 2: 1; last plan {})",
        sha12(&w, "b1")
    );
    assert!(err(&o).lines().any(|l| l == said), "{}", err(&o));
}
