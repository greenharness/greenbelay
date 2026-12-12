//! `handoff-claims`, end to end through the real binary: a `Stop` whose last
//! message carries the handoff marker, a transcript whose turn wrote a ticket
//! with a `## Handoff`, against a temp repository with a bare `origin`.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

const TICKET: &str = "docs/programmes/p/t1.md";

struct World {
    root: PathBuf,
    repo: PathBuf,
    claude: PathBuf,
    global: PathBuf,
    head: String,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root); // a leftover temp directory fails no test
    }
}

struct Reply {
    stdout: String,
}

impl Reply {
    fn silent(&self) -> bool {
        self.stdout.is_empty()
    }
    fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.stdout).unwrap_or_else(|e| panic!("{e}: {:?}", self.stdout))
    }
    fn blocks(&self) -> bool {
        !self.silent() && self.json()["decision"] == "block"
    }
    fn note(&self) -> Option<String> {
        if self.silent() {
            return None;
        }
        self.json()["systemMessage"].as_str().map(str::to_string)
    }
}

impl World {
    /// `main` on a bare `origin` with `src/a.rs`, checked out on `feat/x`.
    fn new(name: &str) -> World {
        let root = std::env::temp_dir().join(format!(
            "greenbelay-handoff-claims-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root); // absent on a first run
        let repo = root.join("repo");
        let remote = root.join("origin.git");
        let claude = root.join("claude");
        for dir in [&repo, &claude] {
            std::fs::create_dir_all(dir).unwrap();
        }
        let global = root.join("global");
        std::fs::write(&global, "").unwrap();
        Command::new("git")
            .args(["init", "-q", "--bare", "--template=", "-b", "main"])
            .arg(&remote)
            .output()
            .expect("git init --bare");
        git(&repo, &["init", "-q", "-b", "main", "--template=", "."]);
        git(&repo, &["config", "user.email", "t@t"]);
        git(&repo, &["config", "user.name", "t"]);
        git(
            &repo,
            &["remote", "add", "origin", &remote.display().to_string()],
        );
        std::fs::create_dir_all(repo.join("src")).unwrap();
        std::fs::write(repo.join("src/a.rs"), "fn a() {}\n").unwrap();
        git(&repo, &["add", "."]);
        git(&repo, &["commit", "-qm", "init"]);
        git(&repo, &["push", "-q", "origin", "main"]);
        git(&repo, &["fetch", "-q", "origin"]);
        git(&repo, &["checkout", "-q", "-b", "feat/x"]);
        let head = git(&repo, &["rev-parse", "--short=9", "HEAD"]);
        World {
            root,
            repo,
            claude,
            global,
            head,
        }
    }

    fn stance(&self, stance: &str) {
        std::fs::write(
            &self.global,
            format!("[greenbelay \"handoff-claims\"]\n\tstance = {stance}\n"),
        )
        .unwrap();
    }

    /// The ticket, written with `handoff` as its `## Handoff`, and a
    /// transcript whose turn wrote it.
    fn ticket(&self, handoff: &str) -> PathBuf {
        let path = self.repo.join(TICKET);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            format!("# T1\n\n## Question\n`src/never.rs`\n\n## Handoff\n{handoff}\n\n## Resolution\n`src/never2.rs`\n"),
        )
        .unwrap();
        let transcript = self.root.join("transcript.jsonl");
        let lines = [
            serde_json::json!({"type": "user", "uuid": "u1", "message": {"role": "user", "content": "hand off now"}}),
            serde_json::json!({"type": "assistant", "uuid": "a1", "message": {"role": "assistant", "content": [
                {"type": "tool_use", "id": "t1", "name": "Write", "input": {"file_path": path, "content": "…"}}
            ]}}),
            serde_json::json!({"type": "user", "uuid": "u2", "message": {"role": "user", "content": [
                {"type": "tool_result", "tool_use_id": "t1", "content": "ok"}
            ]}}),
        ];
        let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
        std::fs::write(&transcript, text).unwrap();
        transcript
    }

    fn payload(&self, transcript: &Path, message: &str) -> serde_json::Value {
        serde_json::json!({
            "hook_event_name": "Stop",
            "session_id": "sess-handoff-1",
            "cwd": self.repo,
            "transcript_path": transcript,
            "last_assistant_message": message,
            "stop_hook_active": false,
        })
    }

    /// A Stop of a turn no hook continued.
    fn stop(&self, transcript: &Path, message: &str) -> Reply {
        self.send(&self.payload(transcript, message), &[])
    }

    /// A Stop of a turn a hook already continued.
    fn stop_continued(&self, transcript: &Path, message: &str) -> Reply {
        let mut payload = self.payload(transcript, message);
        payload["stop_hook_active"] = serde_json::json!(true);
        self.send(&payload, &[])
    }

    fn send(&self, payload: &serde_json::Value, environment: &[(&str, &Path)]) -> Reply {
        let mut child = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
            .arg("hook")
            .env("CLAUDE_CONFIG_DIR", &self.claude)
            .env_remove("XDG_STATE_HOME")
            .env("GIT_CONFIG_GLOBAL", &self.global)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("GREENBELAY_OFF")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            // Long, so a jammed host cannot turn a Stop into a timeout.
            .env("GREENBELAY_STOP_DEADLINE_MS", "60000")
            .envs(environment.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the binary runs");
        child
            .stdin
            .take()
            .unwrap()
            .write_all(payload.to_string().as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert_eq!(out.status.code(), Some(0));
        assert!(
            out.stderr.is_empty(),
            "stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        Reply {
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        }
    }

    fn marker(&self, prompt: &str) -> String {
        format!("Handed off.\n\nsafe to /clear; next: `{prompt}`")
    }
}

#[test]
fn a_missing_path_in_the_handoff_gets_a_note() {
    let world = World::new("missing");
    let transcript = world.ticket(&format!(
        "Edited `src/a.rs` at `{}`; next `src/gone.rs`... is the file to fix.",
        world.head
    ));
    let reply = world.stop(&transcript, &world.marker("resume repo p t1: mid-phase"));
    let note = reply.note().expect("a note to the person");
    assert!(
        note.contains("no such path:\n    src/gone.rs\n    in docs/programmes/p/t1.md\n"),
        "{note}"
    );
    assert!(!note.contains("src/a.rs"), "{note}");
    assert!(!note.contains(&world.head), "{note}");
    assert!(
        !note.contains("src/never"),
        "only the Handoff is read: {note}"
    );
    assert!(!reply.blocks());
}

#[test]
fn every_claim_present_is_silent() {
    let world = World::new("present");
    let transcript = world.ticket(&format!(
        "Edited `src/a.rs` at `{}`, worktree `{}`.",
        world.head,
        world.repo.display()
    ));
    let reply = world.stop(&transcript, &world.marker("resume repo p t1: mid-phase"));
    assert!(reply.silent(), "{}", reply.stdout);
}

#[test]
fn an_unknown_commit_is_named_with_its_repository() {
    let world = World::new("commit");
    let transcript = world.ticket("Last commit `0000000a1`.");
    let reply = world.stop(&transcript, &world.marker("resume repo p t1: mid-phase"));
    let note = reply.note().expect("a note");
    assert!(
        note.contains("no such commit in repo:\n    0000000a1\n"),
        "{note}"
    );
}

#[test]
fn a_stop_without_the_marker_is_silent() {
    let world = World::new("nomarker");
    let transcript = world.ticket("next `src/gone.rs`... is the file to fix.");
    let reply = world.stop(&transcript, "Handed off. Nothing else.");
    assert!(reply.silent(), "{}", reply.stdout);
}

#[test]
fn the_prompts_missing_worktree_is_reported_and_its_plan_path_ignored() {
    let world = World::new("prompt");
    let transcript = world.ticket("Edited `src/a.rs`.");
    let reply = world.stop(
        &transcript,
        &world.marker(
            "resume phase 2: wiring; worktree /missing/wt-f96, plan docs/plans/x.md; read its ## Handoff",
        ));
    let note = reply.note().expect("a note");
    assert!(
        note.contains("no such path:\n    /missing/wt-f96\n    in the next: prompt\n"),
        "{note}"
    );
    assert!(!note.contains("docs/plans/x.md"), "{note}");
}

#[test]
fn deny_continues_the_turn_but_a_continued_turn_gets_a_note() {
    let world = World::new("deny");
    world.stance("deny");
    let transcript = world.ticket("next `src/gone.rs`... is the file to fix.");
    let message = world.marker("resume repo p t1: mid-phase");
    let first = world.stop(&transcript, &message);
    assert!(first.blocks(), "{}", first.stdout);
    assert!(first.json()["reason"]
        .as_str()
        .unwrap()
        .ends_with("then end the turn again."));
    let continued = world.stop_continued(&transcript, &message);
    assert!(!continued.blocks(), "{}", continued.stdout);
    assert!(continued.note().expect("a note").contains("src/gone.rs"));
    let journal = std::fs::read_to_string(world.claude.join("greenbelay/journal.log"))
        .expect("the journal is written");
    assert!(
        journal.contains("continued handoff-claims failed"),
        "a continued turn's record is tagged: {journal}"
    );
}

#[test]
fn observe_journals_and_says_nothing() {
    let world = World::new("observe");
    world.stance("observe");
    let transcript = world.ticket("next `src/gone.rs`... is the file to fix.");
    let reply = world.stop(&transcript, &world.marker("resume repo p t1: mid-phase"));
    assert!(reply.silent(), "{}", reply.stdout);
    let journal = std::fs::read_to_string(world.claude.join("greenbelay/journal.log"))
        .expect("the journal is written");
    assert!(
        journal.contains("handoff-claims") && journal.contains("path src/gone.rs"),
        "{journal}"
    );
}

#[test]
fn plan_phases_opens_continue_wins_over_the_note() {
    let world = World::new("phases");
    std::fs::create_dir_all(world.repo.join("docs/plans")).unwrap();
    std::fs::write(
        world.repo.join("docs/plans/2026-12-12-x.md"),
        "---\nstatus: active\nbranch: feat/x\n---\n# Plan\n\n## Phases\n- [x] Phase 1 — a\n- [ ] Phase 2 — b\n",
    )
    .unwrap();
    git(&world.repo, &["add", "docs/plans"]);
    git(&world.repo, &["commit", "-qm", "docs(plan): x"]);
    let transcript = world.ticket("next `src/gone.rs`... is the file to fix.");
    let reply = world.stop(&transcript, &world.marker("resume repo p t1: mid-phase"));
    assert!(reply.blocks(), "{}", reply.stdout);
    assert!(
        !reply.stdout.contains("handoff-claims"),
        "the note waits: {}",
        reply.stdout
    );
}

#[test]
fn an_inherited_git_dir_points_nowhere_else() {
    let world = World::new("gitdir");
    let other = World::new("gitdir-other");
    // Its own commit, so the two heads differ even when both repositories
    // were made within the same second.
    std::fs::write(other.repo.join("other.txt"), "other\n").unwrap();
    git(&other.repo, &["add", "other.txt"]);
    git(&other.repo, &["commit", "-qm", "other"]);
    assert_ne!(
        git(&other.repo, &["rev-parse", "--short=9", "HEAD"]),
        world.head
    );
    let transcript = world.ticket(&format!(
        "At `{}`, not `0000000a1`; `src/a.rs` holds it.",
        world.head
    ));
    let payload = world.payload(&transcript, &world.marker("resume repo p t1: mid-phase"));
    let git_dir = other.repo.join(".git");
    let reply = world.send(&payload, &[("GIT_DIR", git_dir.as_path())]);
    let note = reply.note().expect("a note");
    assert!(
        note.contains("no such commit in repo:\n    0000000a1\n"),
        "{note}"
    );
    assert!(!note.contains(&world.head), "{note}");
    assert!(!note.contains("src/a.rs"), "{note}");
}
