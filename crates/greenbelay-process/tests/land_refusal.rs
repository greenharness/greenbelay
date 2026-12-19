//! A land the gate's dry run refuses on remote state is still judged, through
//! a stub `greengate` on PATH. This file is its own test process and holds one
//! test, so it may set the process environment.

#![cfg(unix)]

use greenbelay_guard::rules::{AgentTranscript, Confirmed, Context};
use greenbelay_guard::shell::lex;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn confirm(command: &str, cwd: &Path, transcript: &Path) -> Confirmed {
    let parsed = lex(command);
    let cmd = greenbelay_guard::push_target::find(&parsed).expect("a land clause");
    let context = Context {
        platform: None,
        cwd,
        parsed: &parsed,
        background: false,
        timeout_ms: None,
        tool_use_id: "",
        transcript: Some(transcript),
        agent_transcript: AgentTranscript::Main,
        command,
        output: None,
        session: "",
        failed: false,
    };
    greenbelay_process::implementation_review::confirm_push(
        &context,
        cmd,
        greenbelay_guard::rules::Stance::Deny,
    )
}

#[test]
fn a_behind_base_refusal_is_judged_and_the_denial_leads_with_it() {
    let root = std::env::temp_dir().join(format!("gb-land-refusal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let repo = root.join("work");
    let bin = root.join("bin");
    let config = root.join("claude");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(config.join("agents")).unwrap();
    std::fs::write(config.join("agents/implementation-review.md"), "x").unwrap();
    git(&repo, &["init", "-q", "-b", "main", "--template=", "."]);
    git(&repo, &["config", "user.email", "t@t"]);
    git(&repo, &["config", "user.name", "t"]);
    std::fs::write(repo.join("a.txt"), "one\n").unwrap();
    git(&repo, &["add", "a.txt"]);
    git(&repo, &["commit", "-qm", "one"]);
    let base = git(&repo, &["rev-parse", "HEAD"]);
    git(&repo, &["update-ref", "refs/remotes/origin/main", &base]);
    git(&repo, &["checkout", "-q", "-b", "feat"]);
    std::fs::create_dir_all(repo.join("docs/plans")).unwrap();
    std::fs::write(repo.join("docs/plans/p.md"), "plan\n").unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "plan"]);

    let calls = root.join("calls");
    let stub = bin.join("greengate");
    let body = |refused: bool| {
        let json = if refused {
            r#"{"branch":"feat","remote":"origin","push_url":"u","pushed":"'$sha'","dst":"refs/heads/feat","ref":"refs/heads/feat","retried":false,"status":"refused","reason":"behind-base","base":"origin/main","behind":2,"conflicts":null,"carry":null,"next":"rebase","base_check":"fetched","receipt_dir":"/r","lease":false}"#
        } else {
            r#"{"branch":"feat","pushed":"","dst":"refs/heads/feat","status":"refused"}"#
        };
        format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\nsha=$(git rev-parse HEAD)\necho '{json}'\nexit 1\n",
            calls.display()
        )
    };
    let install = |text: String| {
        std::fs::write(&stub, text).unwrap();
        std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    install(body(true));
    let transcript = root.join("t.jsonl");
    std::fs::write(&transcript, "").unwrap();
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    std::env::set_var("PATH", path);
    std::env::set_var("CLAUDE_CONFIG_DIR", &config);

    let verdict = confirm("greengate land --force", &repo, &transcript);
    let Confirmed::YesSaying {
        reason, excerpt, ..
    } = verdict
    else {
        panic!("an unreviewed behind head must be said");
    };
    assert!(reason.starts_with("The gate's dry run refuses this land: behind-base."));
    let rebase = reason
        .find("Rebase onto the base first")
        .expect("the next step");
    let review = reason.find("no implementation review").expect("the review");
    assert!(rebase < review, "{reason}");
    let lead = &reason[..review];
    assert!(lead.lines().all(|l| l.chars().count() <= 80), "{lead}");
    assert!(excerpt.contains("land-refused=behind-base"), "{excerpt}");
    let seen = std::fs::read_to_string(&calls).unwrap();
    assert!(seen.contains("land --dry-run --json --force"), "{seen}");

    // An old-shape refusal names no push: declined as before. A fresh
    // directory keeps the memo from answering for the first one.
    install(body(false));
    let other = root.join("other");
    let moved = Command::new("git")
        .arg("-C")
        .arg(&repo)
        .args(["worktree", "add", "-q"])
        .arg(&other)
        .args(["-b", "feat2"])
        .output()
        .unwrap();
    assert!(moved.status.success(), "{moved:?}");
    match confirm("greengate land", &other, &transcript) {
        Confirmed::No(why) => assert_eq!(why, "land-refused"),
        _ => panic!("an old-shape refusal is declined"),
    }
    let _ = std::fs::remove_dir_all(&root);
}
