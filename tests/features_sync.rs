//! `features-unsynced`, end to end through the real binary: a push of a
//! branch that changes code a feature owns and no file under `features/` is
//! counted in the journal, silently at `observe`; a branch that changes
//! `features/` is counted `synced`; a map greencrag cannot read is
//! `unverifiable`; a repository with no map is not counted at all. The count
//! recipe in `docs/features-unsynced.md` is run here on a journal.
//!
//! greencrag is a stub (`GREENBELAY_GREENCRAG`): a feature `work-tick` owns
//! every path under `src/`.
//!
//! Unix only: the stub is a `sh` script made executable with a Unix mode.
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::Command;

const RULE: &str = "features-unsynced";

/// The count command of `docs/features-unsynced.md`, word for word, with the
/// journal files as its arguments. `the_doc_page_carries_the_tested_recipe`
/// keeps the two the same.
const RECIPE: &str = r#"awk '$1 == "F" && $3 == "features-unsynced" && $4 != "unconfirmed" { r = ""; b = ""; for (i = 10; i <= NF; i++) { if ($i ~ /^repo=/) r = substr($i, 6); if ($i ~ /^branch=/) b = substr($i, 8) } k = r " " b; if (r != "" && b != "" && b != "t25-probe" && $2 >= t[k]) { t[k] = $2; o[k] = $5 } } END { for (k in o) print k, o[k] }' "$@" | sort"#;

const STUB_OWNS_SRC: &str = r#"#!/bin/sh
if tr '\0' '\n' | grep -q '^src/'; then
  printf '%s' '{"schema":"greencrag.for/1","features":[{"id":"work-tick","title":"Tick","file":"features/work-tick.md","matched_code":["src/a.rs"]}],"unmatched_paths":[],"skipped":[]}'
else
  printf '%s' '{"schema":"greencrag.for/1","features":[],"unmatched_paths":[],"skipped":[]}'
fi
"#;

/// Owns `Makefile` and `Cargo.toml` when asked about them.
const STUB_OWNS_CONFIG: &str = r#"#!/bin/sh
if tr '\0' '\n' | grep -qE '^(Makefile|Cargo.toml)$'; then
  printf '%s' '{"schema":"greencrag.for/1","features":[{"id":"work-tick","title":"Tick","file":"features/work-tick.md","matched_code":["Makefile"]}],"unmatched_paths":[],"skipped":[]}'
else
  printf '%s' '{"schema":"greencrag.for/1","features":[],"unmatched_paths":[],"skipped":[]}'
fi
"#;

const STUB_FAILS: &str = "#!/bin/sh\necho 'map broken' >&2\nexit 3\n";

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

#[derive(Debug, PartialEq)]
enum Said {
    Silent,
    Advise(String),
    Deny(String),
}

struct World {
    root: PathBuf,
    stub: PathBuf,
}

impl World {
    fn new(name: &str, stub: &str) -> World {
        let thread: String = format!("{:?}", std::thread::current().id())
            .chars()
            .filter(char::is_ascii_digit)
            .collect();
        let root = std::env::temp_dir().join(format!(
            "greenbelay-features-sync-{name}-{}-{thread}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root); // a leftover of an earlier run, or none
        std::fs::create_dir_all(root.join("claude")).unwrap();
        std::fs::write(root.join("global"), "").unwrap();
        let stub_path = root.join("greencrag");
        std::fs::write(&stub_path, stub).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&stub_path, std::fs::Permissions::from_mode(0o755)).unwrap();
        let world = World {
            root,
            stub: stub_path,
        };
        // The other push rules would speak on the same pushes: this suite is
        // about the count alone.
        world.set_global("greenbelay.push-preview.stance", "observe");
        world.set_global("greenbelay.implementation-review.stance", "observe");
        world.set_global("greenbelay.push-browser-check.stance", "observe");
        world
    }

    /// `main` pushed with `base` files, `feat/x` checked out with `files`
    /// committed on top.
    fn repo(&self, name: &str, base: &[(&str, &str)], files: &[(&str, &str)]) -> PathBuf {
        let dir = self.root.join(name);
        let remote = self.root.join(format!("{name}.git"));
        let init = Command::new("git")
            .args(["init", "-q", "--bare", "--template="])
            .arg(&remote)
            .output()
            .expect("git init --bare");
        assert!(init.status.success(), "git init --bare");
        std::fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "-q", "-b", "main", "--template=", "."]);
        git(&dir, &["config", "user.email", "t@t"]);
        git(&dir, &["config", "user.name", "t"]);
        git(
            &dir,
            &["remote", "add", "origin", &remote.display().to_string()],
        );
        self.commit(&dir, base);
        git(&dir, &["push", "-q", "origin", "main"]);
        git(&dir, &["fetch", "-q", "origin"]);
        git(&dir, &["checkout", "-q", "-b", "feat/x"]);
        self.commit(&dir, files);
        dir
    }

    /// A repository whose `main` keeps a feature map.
    fn mapped(&self, name: &str, files: &[(&str, &str)]) -> PathBuf {
        self.repo(
            name,
            &[
                ("README.md", "readme\n"),
                ("features/work-tick.md", "---\nid: work-tick\n---\n# Tick\n"),
                ("src/a.rs", "fn a() {}\n"),
            ],
            files,
        )
    }

    fn commit(&self, dir: &Path, files: &[(&str, &str)]) {
        for (path, body) in files {
            let file = dir.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, body).unwrap();
        }
        git(dir, &["add", "."]);
        git(dir, &["commit", "-qm", "c"]);
    }

    fn bin(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_greenbelay"));
        command
            .env("CLAUDE_CONFIG_DIR", self.root.join("claude"))
            .env_remove("XDG_STATE_HOME")
            .env("GIT_CONFIG_GLOBAL", self.root.join("global"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GREENBELAY_GREENCRAG", &self.stub)
            .env_remove("GREENBELAY_OFF")
            .env_remove("GREENBELAY_PROBE");
        command
    }

    fn set_global(&self, key: &str, value: &str) {
        let out = Command::new("git")
            .args(["config", "--file"])
            .arg(self.root.join("global"))
            .args([key, value])
            .output()
            .expect("git config");
        assert!(out.status.success());
    }

    fn push(&self, dir: &Path) -> Said {
        self.push_cmd(dir, "git push -u origin feat/x")
    }

    fn push_cmd(&self, dir: &Path, command: &str) -> Said {
        use std::io::Write;
        let payload = serde_json::json!({
            "hook_event_name": "PreToolUse", "tool_name": "Bash",
            "cwd": dir, "session_id": "s1", "prompt_id": "p1",
            "tool_use_id": "toolu_0001", "permission_mode": "default",
            "tool_input": {"command": command}
        });
        let mut child = self
            .bin()
            .arg("hook")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(payload.to_string().as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "a decision exits 0: {:?} {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8(out.stdout).unwrap();
        if stdout.trim().is_empty() {
            return Said::Silent;
        }
        let decision: serde_json::Value = serde_json::from_str(&stdout).unwrap();
        let output = &decision["hookSpecificOutput"];
        if let Some(reason) = output["permissionDecisionReason"].as_str() {
            return Said::Deny(reason.to_string());
        }
        if let Some(text) = output["additionalContext"].as_str() {
            return Said::Advise(text.to_string());
        }
        panic!("unexpected decision: {stdout}");
    }

    fn journal_file(&self) -> PathBuf {
        self.root.join("claude/greenbelay/journal.log")
    }

    fn journal(&self) -> Vec<String> {
        std::fs::read_to_string(self.journal_file())
            .unwrap_or_default()
            .lines()
            .filter(|l| l.starts_with("F ") && l.contains(&format!(" {RULE} ")))
            // The hook's own `unconfirmed <why>` line for every declined
            // confirm is not one of this rule's counted lines.
            .filter(|l| !l.contains(&format!(" {RULE} unconfirmed ")))
            .map(str::to_string)
            .collect()
    }

    /// The count recipe over the given journal files.
    fn count(&self, files: &[&Path]) -> String {
        let out = Command::new("sh")
            .arg("-c")
            .arg(RECIPE)
            .arg("recipe")
            .args(files)
            .output()
            .expect("sh runs");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }
}

fn outcome(line: &str) -> &str {
    line.split_whitespace().nth(4).unwrap_or("")
}

#[test]
fn owned_code_changed_without_features_is_counted_silently_then_synced() {
    let world = World::new("count", STUB_OWNS_SRC);
    let repo = world.mapped("app", &[("src/a.rs", "fn a() { 1; }\n")]);

    assert_eq!(world.push(&repo), Said::Silent, "observe prints nothing");
    let lines = world.journal();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(outcome(&lines[0]), "watched", "{}", lines[0]);
    assert!(lines[0].contains(" branch=feat/x "), "{}", lines[0]);
    assert!(
        lines[0].contains(" features=work-tick paths=1"),
        "{}",
        lines[0]
    );

    // The branch gains its feature delta: the latest line wins.
    world.commit(
        &repo,
        &[(
            "features/work-tick.md",
            "---\nid: work-tick\n---\n# Tick, again\n",
        )],
    );
    assert_eq!(world.push(&repo), Said::Silent);
    let lines = world.journal();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(outcome(&lines[1]), "synced", "{}", lines[1]);

    let counted = world.count(&[&world.journal_file()]);
    assert!(counted.ends_with(" feat/x synced\n"), "{counted:?}");
    assert_eq!(counted.lines().count(), 1, "{counted:?}");
}

#[test]
fn a_repository_without_a_map_is_not_counted() {
    let world = World::new("nomap", STUB_OWNS_SRC);
    let repo = world.repo(
        "plain",
        &[("README.md", "readme\n")],
        &[("src/a.rs", "fn a() {}\n")],
    );
    assert_eq!(world.push(&repo), Said::Silent);
    assert!(world.journal().is_empty(), "{:?}", world.journal());
}

#[test]
fn a_file_named_features_is_not_a_map() {
    let world = World::new("file", STUB_OWNS_SRC);
    let repo = world.repo(
        "flat",
        &[("features", "not a directory\n")],
        &[("src/a.rs", "fn a() {}\n")],
    );
    assert_eq!(world.push(&repo), Said::Silent);
    assert!(world.journal().is_empty(), "{:?}", world.journal());
}

#[test]
fn code_no_feature_owns_and_documents_are_counted_unowned() {
    let world = World::new("unowned", STUB_OWNS_SRC);
    let repo = world.mapped(
        "app",
        &[
            ("tools/x.sh", "true\n"),
            ("docs/guide.md", "g\n"),
            ("src/tests/a.rs", "t\n"),
        ],
    );
    assert_eq!(world.push(&repo), Said::Silent);
    let lines = world.journal();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(outcome(&lines[0]), "unowned", "{}", lines[0]);
}

#[test]
fn a_branch_changing_only_build_configuration_is_unowned() {
    let world = World::new("config", STUB_OWNS_CONFIG);
    let repo = world.mapped(
        "app",
        &[("Makefile", "all:\n"), ("Cargo.toml", "[package]\n")],
    );
    assert_eq!(world.push(&repo), Said::Silent);
    let lines = world.journal();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(outcome(&lines[0]), "unowned", "{}", lines[0]);
}

#[test]
fn a_reverted_owned_change_stops_counting_as_watched() {
    let world = World::new("revert", STUB_OWNS_SRC);
    let repo = world.mapped("app", &[("src/a.rs", "fn a() { 4; }\n")]);
    assert_eq!(world.push(&repo), Said::Silent);
    world.commit(&repo, &[("src/a.rs", "fn a() {}\n")]);
    assert_eq!(world.push(&repo), Said::Silent);
    let counted = world.count(&[&world.journal_file()]);
    assert!(counted.ends_with(" feat/x unowned\n"), "{counted:?}");
}

#[test]
fn a_pushed_commit_that_is_not_head_is_unverifiable() {
    let world = World::new("nothead", STUB_OWNS_SRC);
    let repo = world.mapped("app", &[("src/a.rs", "fn a() { 5; }\n")]);
    git(&repo, &["branch", "-q", "other"]);
    world.commit(&repo, &[("src/b.rs", "fn b() {}\n")]);
    assert_eq!(
        world.push_cmd(&repo, "git push origin other:refs/heads/other"),
        Said::Silent
    );
    let lines = world.journal();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(outcome(&lines[0]), "unverifiable", "{}", lines[0]);
    assert!(lines[0].contains(" branch=other "), "{}", lines[0]);
    assert!(
        lines[0].contains("is not the checkout's HEAD"),
        "{}",
        lines[0]
    );
}

#[test]
fn every_branch_of_a_push_is_counted() {
    let world = World::new("two", STUB_OWNS_SRC);
    let repo = world.mapped("app", &[("src/a.rs", "fn a() { 6; }\n")]);
    assert_eq!(
        world.push_cmd(&repo, "git push origin feat/x feat/x:refs/heads/feat/y"),
        Said::Silent
    );
    let counted = world.count(&[&world.journal_file()]);
    assert!(counted.contains(" feat/x watched\n"), "{counted:?}");
    assert!(counted.contains(" feat/y watched\n"), "{counted:?}");
}

#[test]
fn a_greencrag_past_its_deadline_is_unverifiable() {
    let world = World::new("slow", "#!/bin/sh\nexec sleep 30\n");
    let repo = world.mapped("app", &[("src/a.rs", "fn a() { 7; }\n")]);
    let started = std::time::Instant::now();
    assert_eq!(world.push(&repo), Said::Silent);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(20),
        "{:?}",
        started.elapsed()
    );
    let lines = world.journal();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(outcome(&lines[0]), "unverifiable", "{}", lines[0]);
    assert!(
        lines[0].contains("cause=greencrag timed out after 5 s"),
        "{}",
        lines[0]
    );
}

#[test]
fn a_map_greencrag_cannot_read_is_unverifiable_and_lets_the_push_through() {
    let world = World::new("broken", STUB_FAILS);
    let repo = world.mapped("app", &[("src/a.rs", "fn a() { 2; }\n")]);
    assert_eq!(world.push(&repo), Said::Silent);
    let lines = world.journal();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(outcome(&lines[0]), "unverifiable", "{}", lines[0]);
    assert!(
        lines[0].contains("cause=greencrag exited 3: map broken"),
        "{}",
        lines[0]
    );
}

#[test]
fn at_advise_the_author_reads_the_owning_features_and_deny_is_capped() {
    let world = World::new("advise", STUB_OWNS_SRC);
    let repo = world.mapped("app", &[("src/a.rs", "fn a() { 3; }\n")]);
    world.set_global("greenbelay.features-unsynced.stance", "advise");
    match world.push(&repo) {
        Said::Advise(text) => {
            assert!(
                text.contains(
                    "1 changed path belongs to feature work-tick and no file under features/ changed."
                ),
                "{text}"
            );
            assert!(text.contains("## Features"), "{text}");
        }
        other => panic!("expected advice, got {other:?}"),
    }
    world.set_global("greenbelay.features-unsynced.stance", "deny");
    assert!(
        matches!(world.push(&repo), Said::Advise(_)),
        "deny is capped at advise"
    );
}

#[test]
fn a_probe_check_writes_no_journal_line() {
    let world = World::new("probe", STUB_OWNS_SRC);
    let repo = world.mapped("app", &[("features/work-tick.md", "changed\n")]);
    let before = std::fs::read_to_string(world.journal_file()).unwrap_or_default();
    let out = world
        .bin()
        .env("GREENBELAY_PROBE", "1")
        .args([
            "check",
            "--explain",
            "git push origin HEAD:refs/heads/t25-probe",
            "--cwd",
        ])
        .arg(&repo)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("features-unsynced not confirmed: synced"),
        "{stdout}"
    );
    let after = std::fs::read_to_string(world.journal_file()).unwrap_or_default();
    assert_eq!(before, after, "the journal is unchanged");
}

#[test]
fn the_recipe_keeps_the_latest_line_per_branch_and_drops_probes() {
    let dir =
        std::env::temp_dir().join(format!("greenbelay-features-recipe-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir); // a leftover of an earlier run, or none
    std::fs::create_dir_all(&dir).unwrap();
    let rotated = dir.join("journal.log.1");
    let live = dir.join("journal.log");
    std::fs::write(
        &rotated,
        "F 100 features-unsynced observe watched s1 relais bypassPermissions arm=live repo=relais branch=a tree=x features=f paths=2\n\
         F 101 features-unsynced observe watched s1 relais bypassPermissions arm=live repo=relais branch=b tree=x features=f paths=1\n",
    )
    .unwrap();
    std::fs::write(
        &live,
        "F 200 features-unsynced - synced - relais - arm=live repo=relais branch=a tree=y\n\
         F 201 features-unsynced - unverifiable - relais - arm=live repo=relais branch=c tree=- cause=greencrag timed out after 5 s\n\
         F 202 features-unsynced observe watched s1 relais bypassPermissions arm=live repo=relais branch=t25-probe tree=z features=f paths=1\n\
         F 202 features-unsynced unconfirmed no-owned-code s1 relais default arm=live git push origin repo=relais branch=e\n\
         F 203 push-preview observe watched s1 relais bypassPermissions arm=live repo=relais branch=d\n",
    )
    .unwrap();
    let world = World {
        root: dir.clone(),
        stub: dir.join("unused"),
    };
    // Live first, rotated after: the timestamp decides, not the file order.
    let counted = world.count(&[&live, &rotated]);
    assert_eq!(
        counted,
        "relais a synced\nrelais b watched\nrelais c unverifiable\n"
    );
    let _ = std::fs::remove_dir_all(&dir); // scratch cleanup
}

#[test]
fn the_doc_page_carries_the_tested_recipe() {
    let page = include_str!("../docs/features-unsynced.md");
    assert!(
        page.contains(RECIPE),
        "docs/features-unsynced.md must carry the recipe word for word"
    );
}
