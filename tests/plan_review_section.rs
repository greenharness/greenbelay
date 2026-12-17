//! `greenbelay plan-review section`, end to end through the real binary: it
//! fills the `📍` and `**Verdicts:**` lines of a recorded plan, leaves the
//! Decide and Changed-by lines alone, and does not move the plan's body sha,
//! which is what the plan-review-panel hook binds the reviews to.

use std::path::PathBuf;
use std::process::{Command, Output};

const PLAN: &str = "---\nstatus: active\nplan-id: p-01MA1M92QDM3J8X9ENVC8933JD\n---\n# Plan\n\n## Review panel\n\n👉 **Decide:** none — approve if the bet holds.\n📍 old line · next: Phase 1. Panel: stale.\n**Changed by review:** two edits.\n**Verdicts:** stale.\n📄 Full reviews: x.reviews.md\n\n## Phases\n\n- [ ] Phase 1 — `src/a.rs`\n\nbody text here\n\n<!-- panel: repos=docs reviewers=backend body-sha=0 -->\n";

struct World {
    root: PathBuf,
    plan: PathBuf,
}

impl World {
    fn new(name: &str) -> World {
        let root = std::env::temp_dir().join(format!(
            "greenbelay-plan-review-section-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root); // a leftover of an earlier run
        std::fs::create_dir_all(root.join("claude")).unwrap();
        std::fs::create_dir_all(root.join("plans")).unwrap();
        let plan = std::fs::canonicalize(root.join("plans"))
            .unwrap()
            .join("p.md");
        std::fs::write(&plan, PLAN).unwrap();
        World { root, plan }
    }

    fn bin(&self) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_greenbelay"));
        c.env("CLAUDE_CONFIG_DIR", self.root.join("claude"))
            .env_remove("XDG_STATE_HOME")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("GREENBELAY_OFF");
        c
    }

    fn ledger(&self, rows: &[serde_json::Value]) {
        let dir = self.root.join("claude/greenbelay/plan-review");
        std::fs::create_dir_all(&dir).unwrap();
        let text: String = rows.iter().map(|r| format!("{r}\n")).collect();
        std::fs::write(dir.join("outcomes.jsonl"), text).unwrap();
    }

    fn section(&self, args: &[&str]) -> Output {
        self.bin()
            .args(["plan-review", "section"])
            .arg(&self.plan)
            .args(args)
            .output()
            .unwrap()
    }

    fn sha(&self) -> String {
        let out = self
            .bin()
            .args(["plan-sha", "--short"])
            .arg(&self.plan)
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap()
    }

    fn text(&self) -> String {
        std::fs::read_to_string(&self.plan).unwrap()
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root); // best-effort test cleanup
    }
}

fn row(role: &str, round: u64, verdict: &str, findings: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "schema": "greenbelay-review-outcome-v1", "role": role,
        "model": "claude-sonnet-5-5", "round": round, "verdict": verdict,
        "agent_id": format!("{role}-{round}"),
        "plan_id": "p-01MA1M92QDM3J8X9ENVC8933JD", "plan_path": "/elsewhere/p.md",
        "findings": findings,
    })
}

fn recorded() -> Vec<serde_json::Value> {
    vec![
        row("backend", 1, "rework", serde_json::json!([])),
        row(
            "backend",
            2,
            "approve-with-changes",
            serde_json::json!([{"n": 1, "severity": "low", "note": "carried into implementation"}]),
        ),
        row("unix", 2, "approve", serde_json::json!([])),
    ]
}

fn lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_string).collect()
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

#[test]
fn it_fills_the_two_owned_lines_and_leaves_decide_and_changed_by_alone() {
    let w = World::new("fill");
    w.ledger(&recorded());
    let before = w.text();
    let sha = w.sha();
    let out = w.section(&[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "", "nothing is open");
    let after = w.text();
    let (b, a) = (lines(&before), lines(&after));
    assert_eq!(b.len(), a.len());
    let differing: Vec<usize> = (0..b.len()).filter(|&i| b[i] != a[i]).collect();
    assert_eq!(
        differing.len(),
        2,
        "only the two owned lines change: {after}"
    );
    assert!(
        a[differing[0]].starts_with(
            "📍 docs · 1 phase · 14 words · next: Phase 1. Panel: backend, unix (sonnet-5-5)."
        ),
        "{}",
        a[differing[0]]
    );
    assert!(
        a[differing[1]]
            .starts_with("**Verdicts:** 1 approve, 1 approve-with-changes; 1 carried; words "),
        "{}",
        a[differing[1]]
    );
    assert!(after.contains("👉 **Decide:** none — approve if the bet holds.\n"));
    assert!(after.contains("**Changed by review:** two edits.\n"));
    assert!(
        after.ends_with("body-sha=0 -->\n"),
        "the machine comment stays last"
    );
    assert_eq!(w.sha(), sha, "the body sha does not move");
    let again = w.section(&[]);
    assert!(stderr(&again).contains("unchanged"), "{}", stderr(&again));
    assert_eq!(w.text(), after, "a second run is a no-op");
}

#[test]
fn a_flag_beats_the_line_and_missing_lines_are_named_open() {
    let w = World::new("open");
    w.ledger(&recorded());
    let out = w.section(&["--next", "the verb tests"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(
        w.text().contains("next: the verb tests. Panel:"),
        "{}",
        w.text()
    );

    let bare = PLAN
        .replace("👉 **Decide:** none — approve if the bet holds.\n", "")
        .replace("**Changed by review:** two edits.\n", "")
        .replace("📍 old line · next: Phase 1. Panel: stale.\n", "");
    std::fs::write(&w.plan, bare).unwrap();
    let out = w.section(&[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "{\"open\":[\"decide\",\"changed-by\",\"next\"]}\n"
    );
    assert!(
        stderr(&out).contains("still yours to give: decide, changed-by, next"),
        "{}",
        stderr(&out)
    );
    let text = w.text();
    assert!(text.contains("## Review panel\n\n📍 docs · 1 phase · 14 words. Panel: backend, unix (sonnet-5-5).\n**Verdicts:** "), "{text}");
}

#[test]
fn it_refuses_a_plan_it_cannot_fill() {
    let w = World::new("refuse");
    let none = w.section(&[]);
    assert_eq!(none.status.code(), Some(1));
    assert!(
        stderr(&none).contains("no recorded reviews"),
        "{}",
        stderr(&none)
    );
    w.ledger(&recorded());
    std::fs::write(&w.plan, PLAN.replace("## Review panel", "## Panel")).unwrap();
    let out = w.section(&[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("no `## Review panel` heading"),
        "{}",
        stderr(&out)
    );
    std::fs::write(
        &w.plan,
        PLAN.replace(
            "<!-- panel: repos=docs reviewers=backend body-sha=0 -->\n",
            "",
        ),
    )
    .unwrap();
    assert_eq!(w.section(&[]).status.code(), Some(1));
    for bad in [&["--bogus"][..], &["--next"][..], &["--next", " "][..]] {
        assert_eq!(w.section(bad).status.code(), Some(2), "{bad:?}");
    }
}

#[cfg(unix)]
#[test]
fn it_writes_through_a_symlink_and_reads_its_arguments_like_a_posix_tool() {
    let w = World::new("posix");
    w.ledger(&recorded());
    let link = w.root.join("link.md");
    std::os::unix::fs::symlink(&w.plan, &link).unwrap();
    let out = w
        .bin()
        .args(["plan-review", "section", "--"])
        .arg(&link)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(
        std::fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink(),
        "the link survives"
    );
    assert!(w.text().contains("**Verdicts:** 1 approve"), "{}", w.text());
    let stdin = w
        .bin()
        .args(["plan-review", "section", "-"])
        .output()
        .unwrap();
    assert_eq!(stdin.status.code(), Some(2));
    assert!(stderr(&stdin).contains("stdin is never read"));
    let help = w
        .bin()
        .args(["plan-review", "section", "-h"])
        .output()
        .unwrap();
    assert_eq!(help.status.code(), Some(0));
    assert!(stdout(&help).contains("Exit codes:"));
}
