//! `greenbelay worktree start|finish` through the real binary, on scratch
//! repositories with a bare local origin and a scratch CLAUDE_CONFIG_DIR.
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_greenbelay");

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn commit_file(dir: &Path, file: &str, text: &str) {
    std::fs::write(dir.join(file), text).unwrap();
    git(dir, &["add", file]);
    git(dir, &["commit", "-q", "-m", &format!("add {file}")]);
}

struct World {
    top: PathBuf,
    root: PathBuf,
    repo: PathBuf,
}

impl World {
    fn new(tag: &str) -> World {
        let top = std::env::temp_dir().join(format!("gb-worktree-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&top); // a missing directory is the normal first run
        std::fs::create_dir_all(top.join("root")).unwrap();
        let top = std::fs::canonicalize(&top).unwrap();
        let root = top.join("root");
        let origin = top.join("origin.git");
        git(&top, &["init", "-q", "--bare", "-b", "main", "origin.git"]);
        let repo = root.join("app");
        git(&root, &["clone", "-q", origin.to_str().unwrap(), "app"]);
        git(&repo, &["checkout", "-q", "-b", "main"]);
        commit_file(&repo, "README.md", "x\n");
        git(&repo, &["push", "-q", "-u", "origin", "main"]);
        git(&repo, &["remote", "set-head", "origin", "main"]);
        World { top, root, repo }
    }

    fn run(&self, cwd: &Path, args: &[&str]) -> Output {
        Command::new(BIN)
            .current_dir(cwd)
            .arg("worktree")
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .env("CLAUDE_CONFIG_DIR", self.top.join("config"))
            .env_remove("XDG_STATE_HOME")
            .env("GREENBELAY_PLAN_ROOT", &self.root)
            .output()
            .expect("runs")
    }

    fn start(&self, slug: &str, branch: &str, extra: &[&str]) -> Output {
        let mut args = vec!["start", "app", slug, "--branch", branch, "--json"];
        args.extend_from_slice(extra);
        self.run(&self.root, &args)
    }

    fn tree(&self, slug: &str) -> PathBuf {
        self.root.join(format!("app-wt-{slug}"))
    }
}

fn json(out: &Output) -> serde_json::Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "stdout is not JSON ({e}): {} / {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    })
}

fn code(out: &Output) -> i32 {
    out.status.code().unwrap()
}

/// Merges `branch` into main on origin, as a merge commit.
fn merge_into_main(world: &World, branch: &str) {
    let repo = &world.repo;
    git(repo, &["fetch", "-q", "origin"]);
    git(
        repo,
        &[
            "merge",
            "-q",
            "--no-ff",
            "-m",
            "merge",
            &format!("origin/{branch}"),
        ],
    );
    git(repo, &["push", "-q", "origin", "main"]);
}

#[test]
fn start_adds_an_untracked_worktree_and_names_it() {
    let world = World::new("start");
    let out = world.start("t1", "feat/one", &[]);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stderr));
    let doc = json(&out);
    assert_eq!(doc["path"], world.tree("t1").to_str().unwrap());
    assert_eq!(doc["status"], "done");
    assert!(world.tree("t1").join("README.md").is_file());
    let upstream = Command::new("git")
        .current_dir(world.tree("t1"))
        .args(["config", "--get", "branch.feat/one.remote"])
        .output()
        .unwrap();
    assert!(
        !upstream.status.success(),
        "the branch must not track origin/main"
    );
    // Without --json the bare path is the whole stdout.
    let bare = world.run(&world.root, &["start", "app", "t2", "--branch", "feat/two"]);
    assert_eq!(code(&bare), 0);
    assert_eq!(
        String::from_utf8_lossy(&bare.stdout).trim(),
        world.tree("t2").to_str().unwrap()
    );
}

#[test]
fn an_overlap_on_the_board_stops_start_before_anything_is_created() {
    let world = World::new("overlap");
    git(&world.repo, &["checkout", "-q", "-b", "feat/busy"]);
    commit_file(&world.repo, "busy.txt", "wip\n");
    git(&world.repo, &["push", "-q", "origin", "feat/busy"]);
    git(&world.repo, &["checkout", "-q", "main"]);
    let out = world.start("t1", "feat/busy", &[]);
    assert_eq!(code(&out), 1, "{}", String::from_utf8_lossy(&out.stderr));
    let doc = json(&out);
    assert_eq!(doc["open_decision"], "overlap");
    assert!(!doc["overlaps"].as_array().unwrap().is_empty());
    assert!(!world.tree("t1").exists());
}

#[test]
fn an_existing_merged_branch_is_refused_with_nothing_created() {
    let world = World::new("exists");
    git(&world.repo, &["branch", "feat/old"]);
    let out = world.start("t1", "feat/old", &[]);
    assert_eq!(code(&out), 2, "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!world.tree("t1").exists());
}

#[test]
fn a_failing_setup_argv_keeps_the_worktree_and_exits_one() {
    let world = World::new("setup");
    commit_file(
        &world.repo,
        "relais.toml",
        "[[verification.profiles.default.setup]]\nargv = [\"false\"]\n",
    );
    git(&world.repo, &["push", "-q", "origin", "main"]);
    let out = world.start("t1", "feat/s", &[]);
    assert_eq!(code(&out), 1, "{}", String::from_utf8_lossy(&out.stderr));
    let doc = json(&out);
    assert_eq!(doc["failed_argv"][0], "false");
    assert_eq!(doc["bootstrap"], "declared");
    assert!(world.tree("t1").is_dir());
    let skipped = world.start("t2", "feat/s2", &["--no-bootstrap"]);
    assert_eq!(
        code(&skipped),
        0,
        "{}",
        String::from_utf8_lossy(&skipped.stderr)
    );
}

/// A start over `files`, each a setup table running the given program.
fn start_with_setups(tag: &str, files: &[(&str, &str)]) -> (Output, World) {
    let world = World::new(tag);
    for (file, program) in files {
        commit_file(
            &world.repo,
            file,
            &format!("[[verification.profiles.default.setup]]\nargv = [\"{program}\"]\n"),
        );
    }
    git(&world.repo, &["push", "-q", "origin", "main"]);
    let out = world.start("t1", "feat/s", &[]);
    (out, world)
}

#[test]
fn greenlift_toml_is_read_as_relais_toml_and_wins_over_it() {
    for (tag, files) in [
        ("gl-only", &[("greenlift.toml", "false")][..]),
        (
            "gl-wins",
            &[("relais.toml", "relais-setup"), ("greenlift.toml", "false")][..],
        ),
    ] {
        let (out, _world) = start_with_setups(tag, files);
        assert_eq!(code(&out), 1, "{}", String::from_utf8_lossy(&out.stderr));
        let doc = json(&out);
        assert_eq!(doc["failed_argv"][0], "false", "{tag}");
        assert_eq!(doc["bootstrap"], "declared");
    }
}

#[test]
fn an_unreadable_greenlift_toml_is_named_and_does_not_fall_back() {
    let world = World::new("gl-unreadable");
    commit_file(
        &world.repo,
        "relais.toml",
        "[[verification.profiles.default.setup]]\nargv = [\"false\"]\n",
    );
    // A directory: present, and not readable as a file.
    std::fs::create_dir(world.repo.join("greenlift.toml")).unwrap();
    commit_file(&world.repo, "greenlift.toml/keep", "x");
    git(&world.repo, &["push", "-q", "origin", "main"]);
    let out = world.start("t1", "feat/u", &[]);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(code(&out), 1, "{err}");
    assert_eq!(json(&out)["reason"], "setup unreadable");
    assert!(err.contains("cannot read greenlift.toml:"), "{err}");
}

#[test]
fn an_unreachable_origin_exits_three() {
    let world = World::new("offline");
    git(
        &world.repo,
        &["remote", "set-url", "origin", "/nonexistent/origin.git"],
    );
    let out = world.start("t1", "feat/o", &[]);
    assert_eq!(code(&out), 3, "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(json(&out)["status"], "stopped");
    assert!(!world.tree("t1").exists());
}

/// The real git, found on the inherited `PATH` before a stub shadows it.
fn real_git() -> String {
    let out = Command::new("sh")
        .args(["-c", "command -v git"])
        .output()
        .expect("sh runs");
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert!(path.starts_with('/'), "git is not on PATH: {path:?}");
    path
}

/// A `git` that fails one call (`case` is a `case` pattern over `$*`, then the
/// shell lines that replace it) and `exec`s the real git for every other.
/// Written under a temp name and renamed, so no thread forks while it is
/// open for writing (ETXTBSY). Returns the directory to put first on PATH.
fn stub_git(world: &World, pattern: &str, body: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let dir = world.top.join("stub-bin");
    std::fs::create_dir_all(&dir).unwrap();
    let script = format!(
        "#!/bin/sh\ncase \"$*\" in\n{pattern})\n{body}\n;;\nesac\nexec '{}' \"$@\"\n",
        real_git()
    );
    let temp = dir.join("git.tmp");
    std::fs::write(&temp, script).unwrap();
    std::fs::set_permissions(&temp, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::rename(&temp, dir.join("git")).unwrap();
    dir
}

impl World {
    /// `run`, with `stub` first on the inherited PATH and the fetch bounded
    /// at one second.
    fn run_with_path(&self, stub: &Path, cwd: &Path, args: &[&str]) -> Output {
        let inherited = std::env::var_os("PATH").unwrap_or_default();
        let path = std::env::join_paths(
            std::iter::once(stub.to_path_buf()).chain(std::env::split_paths(&inherited)),
        )
        .expect("PATH joins");
        Command::new(BIN)
            .current_dir(cwd)
            .arg("worktree")
            .args(args)
            .env("PATH", path)
            .env("GREENBELAY_WORKTREE_FETCH_SECONDS", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .env("CLAUDE_CONFIG_DIR", self.top.join("config"))
            .env_remove("XDG_STATE_HOME")
            .env("GREENBELAY_PLAN_ROOT", &self.root)
            .output()
            .expect("runs")
    }
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn a_fetch_past_its_bound_names_the_bound_in_detail() {
    let world = World::new("fetch-timeout");
    let stub = stub_git(&world, "fetch*", "exec sleep 30");
    let began = std::time::Instant::now();
    let out = world.run_with_path(
        &stub,
        &world.root,
        &["start", "app", "t1", "--branch", "feat/f", "--json"],
    );
    assert!(
        began.elapsed() < std::time::Duration::from_secs(10),
        "the kill, not the sleep, must end the fetch: {:?}",
        began.elapsed()
    );
    assert_eq!(code(&out), 3, "{}", stderr(&out));
    let doc = json(&out);
    assert_eq!(doc["reason"], "fetch unavailable");
    assert_eq!(doc["detail"], "timed out after 1s");
    assert!(
        stderr(&out).contains(
            "fetch failed (timed out after 1s): the board is a gap; retry when origin answers"
        ),
        "{}",
        stderr(&out)
    );
    assert!(!world.tree("t1").exists());
}

#[test]
fn a_finish_fetch_past_its_bound_names_the_bound_in_detail() {
    let world = World::new("finish-fetch-timeout");
    let tree = started_with_work(&world, "t1", "feat/f");
    let stub = stub_git(&world, "fetch*", "exec sleep 30");
    let out = world.run_with_path(
        &stub,
        &world.root,
        &["finish", tree.to_str().unwrap(), "--json"],
    );
    assert_eq!(code(&out), 3, "{}", stderr(&out));
    let doc = json(&out);
    assert_eq!(doc["reason"], "fetch unavailable");
    assert_eq!(doc["detail"], "timed out after 1s");
    assert!(
        stderr(&out).contains(
            "fetch failed (timed out after 1s): the merged check would read stale refs; retry when origin answers"
        ),
        "{}",
        stderr(&out)
    );
    assert!(tree.is_dir());
}

#[test]
fn a_refused_worktree_add_carries_git_stderr_in_detail() {
    let world = World::new("add-refused");
    let stub = stub_git(
        &world,
        "worktree\\ add*",
        "echo 'fatal: stub refused add' >&2\nexit 128",
    );
    let out = world.run_with_path(
        &stub,
        &world.root,
        &["start", "app", "t1", "--branch", "feat/r", "--json"],
    );
    assert_eq!(code(&out), 2, "{}", stderr(&out));
    let doc = json(&out);
    assert_eq!(doc["reason"], "worktree add refused");
    assert_eq!(doc["detail"], "fatal: stub refused add");
    assert!(
        stderr(&out).contains("git worktree add refused: fatal: stub refused add"),
        "{}",
        stderr(&out)
    );
    assert!(!world.tree("t1").exists());
    let branch = Command::new("git")
        .current_dir(&world.repo)
        .args(["rev-parse", "--verify", "-q", "refs/heads/feat/r"])
        .output()
        .unwrap();
    assert!(!branch.status.success(), "no branch is made");
}

#[test]
fn an_unreadable_tree_status_stops_finish_with_its_detail() {
    let world = World::new("status-unreadable");
    let tree = started_with_work(&world, "t1", "feat/u");
    let stub = stub_git(
        &world,
        "status\\ --porcelain",
        "echo 'fatal: stub status' >&2\nexit 128",
    );
    let out = world.run_with_path(
        &stub,
        &world.root,
        &["finish", tree.to_str().unwrap(), "--json"],
    );
    assert_eq!(code(&out), 1, "{}", stderr(&out));
    let doc = json(&out);
    assert_eq!(doc["reason"], "cannot read the tree status");
    assert_eq!(doc["detail"], "git status --porcelain: fatal: stub status");
    assert!(
        stderr(&out).contains(
            "cannot read the tree status (git status --porcelain: fatal: stub status); nothing was removed"
        ),
        "{}",
        stderr(&out)
    );
    assert!(tree.is_dir());
}

/// Starts a worktree, commits in it and pushes the branch to origin.
fn started_with_work(world: &World, slug: &str, branch: &str) -> PathBuf {
    let out = world.start(slug, branch, &[]);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stderr));
    let tree = world.tree(slug);
    commit_file(&tree, &format!("{slug}.txt"), "work\n");
    git(&tree, &["push", "-q", "origin", branch]);
    tree
}

#[test]
fn finish_keeps_unmerged_work() {
    let world = World::new("unmerged");
    let tree = started_with_work(&world, "t1", "feat/a");
    let out = world.run(&world.root, &["finish", tree.to_str().unwrap(), "--json"]);
    assert_eq!(code(&out), 1, "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(json(&out)["reason"], "kept");
    assert!(tree.is_dir());
    assert!(!git(&world.repo, &["branch", "--list", "feat/a"]).is_empty());
}

#[test]
fn finish_removes_merged_work_and_its_branch() {
    let world = World::new("merged");
    let tree = started_with_work(&world, "t1", "feat/b");
    merge_into_main(&world, "feat/b");
    let out = world.run(&world.root, &["finish", tree.to_str().unwrap(), "--json"]);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!tree.exists());
    assert!(git(&world.repo, &["branch", "--list", "feat/b"]).is_empty());
    let again = world.run(&world.root, &["finish", tree.to_str().unwrap()]);
    assert_eq!(code(&again), 2, "a removed path is an unknown path");
}

#[test]
fn finish_keeps_a_merged_tree_that_holds_an_untracked_file() {
    let world = World::new("untracked");
    let tree = started_with_work(&world, "t1", "feat/c");
    merge_into_main(&world, "feat/c");
    std::fs::write(tree.join("scratch.txt"), "mine\n").unwrap();
    let out = world.run(&world.root, &["finish", tree.to_str().unwrap(), "--json"]);
    assert_eq!(code(&out), 1, "{}", String::from_utf8_lossy(&out.stderr));
    assert!(tree.join("scratch.txt").is_file());
}

#[test]
fn finish_refuses_from_inside_the_worktree() {
    let world = World::new("inside");
    let tree = started_with_work(&world, "t1", "feat/d");
    let out = world.run(&tree, &["finish", tree.to_str().unwrap()]);
    assert_eq!(code(&out), 2);
    assert!(tree.is_dir());
}

#[test]
fn abandon_removes_pushed_work_and_refuses_unpushed_commits() {
    let world = World::new("abandon");
    let pushed = started_with_work(&world, "t1", "feat/e");
    let local = started_with_work(&world, "t2", "feat/f");
    commit_file(&local, "local-only.txt", "x\n");
    let refused = world.run(
        &world.root,
        &["finish", local.to_str().unwrap(), "--abandon", "--json"],
    );
    assert_eq!(
        code(&refused),
        2,
        "{}",
        String::from_utf8_lossy(&refused.stderr)
    );
    assert!(local.is_dir());
    let out = world.run(
        &world.root,
        &["finish", pushed.to_str().unwrap(), "--abandon"],
    );
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!pushed.exists());
}

#[test]
fn finish_removes_a_squash_merged_branch_by_guarded_ref_delete() {
    let world = World::new("squash");
    let tree = started_with_work(&world, "t1", "feat/g");
    let repo = &world.repo;
    git(repo, &["fetch", "-q", "origin"]);
    git(repo, &["merge", "-q", "--squash", "origin/feat/g"]);
    git(repo, &["commit", "-q", "-m", "squashed"]);
    git(repo, &["push", "-q", "origin", "main"]);
    let out = world.run(&world.root, &["finish", tree.to_str().unwrap(), "--json"]);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(json(&out)["branch_kept"], false);
    assert!(!tree.exists());
    assert!(git(repo, &["branch", "--list", "feat/g"]).is_empty());
}

#[test]
fn finish_keeps_a_tree_with_a_modified_tracked_file() {
    let world = World::new("tracked");
    let tree = started_with_work(&world, "t1", "feat/h");
    merge_into_main(&world, "feat/h");
    std::fs::write(tree.join("README.md"), "edited\n").unwrap();
    let out = world.run(&world.root, &["finish", tree.to_str().unwrap(), "--json"]);
    assert_eq!(code(&out), 1, "{}", String::from_utf8_lossy(&out.stderr));
    assert!(tree.is_dir());
}

#[test]
fn finish_keeps_work_merged_only_in_a_local_main() {
    let world = World::new("local-merge");
    let tree = started_with_work(&world, "t1", "feat/i");
    git(&world.repo, &["fetch", "-q", "origin"]);
    git(
        &world.repo,
        &["merge", "-q", "--no-ff", "-m", "local", "origin/feat/i"],
    );
    // origin/main does not hold it: the merge was never pushed.
    let out = world.run(&world.root, &["finish", tree.to_str().unwrap(), "--json"]);
    assert_eq!(code(&out), 1, "{}", String::from_utf8_lossy(&out.stderr));
    assert!(tree.is_dir());
}

#[test]
fn finish_leaves_a_locked_worktree_to_git() {
    let world = World::new("locked");
    let tree = started_with_work(&world, "t1", "feat/j");
    merge_into_main(&world, "feat/j");
    git(&world.repo, &["worktree", "lock", tree.to_str().unwrap()]);
    let out = world.run(&world.root, &["finish", tree.to_str().unwrap(), "--json"]);
    assert_eq!(code(&out), 1, "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(json(&out)["reason"], "git refused removal");
    assert!(tree.is_dir());
}

#[test]
fn start_refuses_a_slug_that_escapes_the_parent_directory() {
    let world = World::new("slug");
    let out = world.start("../evil", "feat/k", &[]);
    assert_eq!(code(&out), 2, "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!world.top.join("evil").exists());
}

#[test]
fn two_concurrent_starts_of_one_branch_leave_one_worktree() {
    let world = World::new("race");
    let first = std::thread::scope(|scope| {
        let a = scope.spawn(|| world.start("t1", "feat/race", &[]));
        let b = scope.spawn(|| world.start("t2", "feat/race", &[]));
        [a.join().unwrap(), b.join().unwrap()]
    });
    let codes: Vec<i32> = first.iter().map(code).collect();
    assert_eq!(codes.iter().filter(|c| **c == 0).count(), 1, "{codes:?}");
    assert!(codes.iter().all(|c| matches!(c, 0..=2)), "{codes:?}");
    let made = [world.tree("t1").exists(), world.tree("t2").exists()];
    assert_eq!(made.iter().filter(|m| **m).count(), 1);
}

#[test]
fn finish_keeps_a_worktree_a_session_owns_even_with_abandon() {
    let world = World::new("owned");
    let tree = started_with_work(&world, "t1", "feat/l");
    merge_into_main(&world, "feat/l");
    let pid = std::process::id();
    std::fs::create_dir_all(world.top.join("sessions")).unwrap();
    std::fs::write(
        world.top.join("sessions").join(format!("{pid}.json")),
        format!(
            r#"{{"sessionId":"33333333-cccc-4ccc-8ccc-cccccccccccc","name":"owner-a","pid":{pid},"startedAt":1700000000000,"peerProtocol":1}}"#
        ),
    )
    .unwrap();
    let claim = Command::new(BIN)
        .current_dir(&tree)
        .args(["owner", "claim"])
        .env("HOME", world.top.join("home"))
        .env("CLAUDE_CONFIG_DIR", world.top.join("config"))
        .env("GREENBELAY_HOST_SESSIONS_DIR", world.top.join("sessions"))
        .env("GREENBELAY_TEST_CALLER_PID", std::process::id().to_string())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .env_remove("XDG_STATE_HOME")
        .output()
        .unwrap();
    assert!(
        claim.status.success(),
        "{}",
        String::from_utf8_lossy(&claim.stderr)
    );
    for extra in [
        &[][..],
        &["--abandon"][..],
        &["--dry-run"][..],
        &["--abandon", "--dry-run"][..],
    ] {
        let mut args = vec!["finish", tree.to_str().unwrap(), "--json"];
        args.extend_from_slice(extra);
        let out = Command::new(BIN)
            .current_dir(&world.root)
            .arg("worktree")
            .args(&args)
            .env("HOME", world.top.join("home"))
            .env("CLAUDE_CONFIG_DIR", world.top.join("config"))
            .env("GREENBELAY_HOST_SESSIONS_DIR", world.top.join("sessions"))
            .env("GREENBELAY_TEST_CALLER_PID", std::process::id().to_string())
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GREENBELAY_PLAN_ROOT", &world.root)
            .env_remove("XDG_STATE_HOME")
            .output()
            .unwrap();
        assert_eq!(
            code(&out),
            1,
            "{extra:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(tree.is_dir());
        let doc = json(&out);
        assert_eq!(doc["reason"], "kept", "{extra:?}");
        assert!(!doc["owner"].is_null(), "{extra:?}: the owner is named");
    }
}

#[test]
fn a_setup_table_start_cannot_read_stops_instead_of_guessing() {
    let world = World::new("unreadable");
    commit_file(
        &world.repo,
        "relais.toml",
        "[[verification.profiles.default.setup]]\nargv = ['x']\n",
    );
    git(&world.repo, &["push", "-q", "origin", "main"]);
    let out = world.start("t1", "feat/u", &[]);
    assert_eq!(code(&out), 1, "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(json(&out)["reason"], "setup unreadable");
}

#[test]
fn an_unreadable_relais_toml_is_named_and_not_skipped() {
    let world = World::new("rl-unreadable");
    // A directory: present, and not readable as a file.
    std::fs::create_dir(world.repo.join("relais.toml")).unwrap();
    commit_file(&world.repo, "relais.toml/keep", "x");
    git(&world.repo, &["push", "-q", "origin", "main"]);
    let out = world.start("t1", "feat/u", &[]);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(code(&out), 1, "{err}");
    assert!(err.contains("cannot read relais.toml:"), "{err}");
}

#[test]
fn a_boolean_flag_with_a_value_is_a_usage_error() {
    let world = World::new("boolflag");
    let out = world.run(&world.root, &["finish", "/nowhere", "--abandon=no"]);
    assert_eq!(code(&out), 2);
}

#[test]
fn finish_stops_on_a_detached_head() {
    let world = World::new("detached");
    let tree = started_with_work(&world, "t1", "feat/v");
    git(&tree, &["checkout", "-q", "--detach"]);
    let out = world.run(&world.root, &["finish", tree.to_str().unwrap(), "--json"]);
    assert_eq!(code(&out), 1, "{}", String::from_utf8_lossy(&out.stderr));
    assert!(tree.is_dir());
}

#[test]
fn dry_run_flag_edges() {
    let world = World::new("dry-edges");
    let before = snapshot(&world);
    let skip = world.start(
        "t1",
        "feat/n",
        &["--dry-run", "--no-bootstrap", "--dry-run"],
    );
    assert_eq!(code(&skip), 0, "{}", String::from_utf8_lossy(&skip.stderr));
    assert_eq!(json(&skip)["bootstrap"], "skipped");
    assert_eq!(json(&skip)["status"], "dry-run");
    assert_eq!(json(&skip)["reason"], "would start");
    let base = world.start("t1", "feat/n", &["--dry-run", "--base", "origin/nope"]);
    assert_eq!(code(&base), 2);
    assert_eq!(json(&base)["reason"], "worktree add refused");
    let valued = world.start("t1", "feat/n", &["--dry-run=x"]);
    assert_eq!(code(&valued), 2);
    assert_eq!(snapshot(&world), before);
    git(
        &world.repo,
        &["remote", "set-url", "origin", "/nonexistent/origin.git"],
    );
    let offline = world.start("t1", "feat/n", &["--dry-run"]);
    assert_eq!(code(&offline), 3);
    assert!(!String::from_utf8_lossy(&offline.stderr).contains("would start"));
    assert_eq!(snapshot(&world), before);
}

/// What a dry run must leave alone: the worktree list, the local branches,
/// the parent directory's entries.
fn snapshot(world: &World) -> (String, String, Vec<String>) {
    let mut names: Vec<String> = std::fs::read_dir(&world.root)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    (
        git(&world.repo, &["worktree", "list", "--porcelain"]),
        git(&world.repo, &["for-each-ref", "refs/heads"]),
        names,
    )
}

#[test]
fn start_dry_run_reports_the_verdict_and_creates_nothing() {
    let world = World::new("dry-start");
    let before = snapshot(&world);
    let out = world.start("t1", "feat/dry", &["--dry-run"]);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stderr));
    let doc = json(&out);
    assert_eq!(doc["status"], "dry-run");
    assert_eq!(doc["reason"], "would start");
    assert_eq!(doc["path"], world.tree("t1").to_str().unwrap());
    assert_eq!(doc["bootstrap"], "would run");
    assert_eq!(snapshot(&world), before);
    let bare = world.run(
        &world.root,
        &["start", "app", "t1", "--branch", "feat/dry", "--dry-run"],
    );
    assert_eq!(code(&bare), 0);
    assert_eq!(
        String::from_utf8_lossy(&bare.stdout).trim(),
        format!("would start {}", world.tree("t1").display()),
        "a would-line, never a bare path to cd into"
    );
    assert_eq!(snapshot(&world), before);
    // The same call without the flag now creates it.
    let real = world.start("t1", "feat/dry", &[]);
    assert_eq!(code(&real), 0, "{}", String::from_utf8_lossy(&real.stderr));
    assert!(world.tree("t1").is_dir());
}

#[test]
fn start_dry_run_stops_where_the_real_verb_stops() {
    let world = World::new("dry-start-stops");
    git(&world.repo, &["branch", "feat/old"]);
    let exists = world.start("t1", "feat/old", &["--dry-run"]);
    assert_eq!(code(&exists), 2);
    assert_eq!(json(&exists)["reason"], "branch exists");
    std::fs::create_dir(world.tree("t2")).unwrap();
    let taken = world.start("t2", "feat/new", &["--dry-run"]);
    assert_eq!(code(&taken), 2);
    assert_eq!(json(&taken)["reason"], "path exists");
    git(&world.repo, &["checkout", "-q", "-b", "feat/busy"]);
    commit_file(&world.repo, "busy.txt", "wip\n");
    git(&world.repo, &["push", "-q", "origin", "feat/busy"]);
    git(&world.repo, &["checkout", "-q", "main"]);
    let before = snapshot(&world);
    let busy = world.start("t3", "feat/busy", &["--dry-run"]);
    assert_eq!(code(&busy), 1);
    assert_eq!(json(&busy)["open_decision"], "overlap");
    assert_eq!(snapshot(&world), before);
    assert!(!world.tree("t3").exists());
}

#[test]
fn finish_dry_run_reports_the_verdict_and_removes_nothing() {
    let world = World::new("dry-finish");
    let tree = started_with_work(&world, "t1", "feat/e");
    let path = tree.to_str().unwrap();
    let kept = world.run(&world.root, &["finish", path, "--dry-run", "--json"]);
    assert_eq!(code(&kept), 1, "unmerged work is kept, as without the flag");
    assert_eq!(json(&kept)["reason"], "kept");
    merge_into_main(&world, "feat/e");
    let before = snapshot(&world);
    let out = world.run(&world.root, &["finish", path, "--dry-run", "--json"]);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stderr));
    let doc = json(&out);
    assert_eq!(doc["status"], "dry-run");
    assert_eq!(doc["reason"], "would remove");
    assert_eq!(doc["would_delete_branch"], true);
    assert!(tree.is_dir());
    assert_eq!(snapshot(&world), before);
    let bare = world.run(&world.root, &["finish", path, "--dry-run"]);
    assert_eq!(code(&bare), 0);
    assert_eq!(
        String::from_utf8_lossy(&bare.stdout).trim(),
        format!("would remove {path}")
    );
    let real = world.run(&world.root, &["finish", path]);
    assert_eq!(code(&real), 0, "{}", String::from_utf8_lossy(&real.stderr));
    assert!(!tree.exists());
}

#[test]
fn finish_dry_run_with_abandon_refuses_unpushed_commits() {
    let world = World::new("dry-abandon");
    let tree = started_with_work(&world, "t1", "feat/f");
    commit_file(&tree, "local.txt", "only here\n");
    let before = snapshot(&world);
    let out = world.run(
        &world.root,
        &[
            "finish",
            tree.to_str().unwrap(),
            "--abandon",
            "--dry-run",
            "--json",
        ],
    );
    assert_eq!(code(&out), 2, "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(json(&out)["reason"], "unpushed commits");
    assert!(tree.is_dir());
    assert_eq!(snapshot(&world), before);
}

#[test]
fn finish_dry_run_with_abandon_would_remove_pushed_work() {
    let world = World::new("dry-abandon-ok");
    let tree = started_with_work(&world, "t1", "feat/g");
    let before = snapshot(&world);
    let out = world.run(
        &world.root,
        &[
            "finish",
            tree.to_str().unwrap(),
            "--abandon",
            "--dry-run",
            "--json",
        ],
    );
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(json(&out)["reason"], "would remove");
    assert!(tree.is_dir());
    assert_eq!(snapshot(&world), before);
}

/// Starts `start` with `argv` as the setup, waits until it bootstraps, runs
/// `before`, sends `signal` and returns the finished process's output.
#[cfg(unix)]
fn interrupted_start(
    world: &World,
    script: &str,
    signal: &str,
    before: impl FnOnce(&World),
) -> (Option<i32>, String, String) {
    use std::io::{BufRead as _, BufReader, Read as _};
    use std::process::Stdio;
    commit_file(
        &world.repo,
        "relais.toml",
        &format!(
            "[[verification.profiles.default.setup]]\nargv = [\"sh\", \"-c\", \"touch '{}'; {script}\"]\n",
            world.top.join("up").display()
        ),
    );
    git(&world.repo, &["push", "-q", "origin", "main"]);
    let mut command = Command::new(BIN);
    default_sigint(&mut command);
    let mut child = command
        .current_dir(&world.root)
        .args([
            "worktree", "start", "app", "t1", "--branch", "feat/int", "--json",
        ])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("CLAUDE_CONFIG_DIR", world.top.join("config"))
        .env_remove("XDG_STATE_HOME")
        .env("GREENBELAY_PLAN_ROOT", &world.root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("runs");
    let mut reader = BufReader::new(child.stderr.take().unwrap());
    let mut line = String::new();
    loop {
        line.clear();
        assert!(
            reader.read_line(&mut line).unwrap() > 0,
            "stderr ended first"
        );
        if line.contains("bootstrap: ") {
            break;
        }
    }
    assert!(world.tree("t1").is_dir());
    // The setup runs: it has touched its marker.
    for _ in 0..100 {
        if world.top.join("up").exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(world.top.join("up").exists(), "the setup never started");
    before(world);
    let sent = Command::new("kill")
        .args([signal, &child.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let status = child.wait().unwrap();
    let mut doc = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut doc)
        .unwrap();
    let mut rest = String::new();
    reader.read_to_string(&mut rest).unwrap();
    (status.code(), doc, rest)
}

#[cfg(unix)]
#[test]
fn an_interrupt_during_bootstrap_removes_the_half_made_worktree() {
    let world = World::new("sigint");
    let (code, doc, _) = interrupted_start(&world, "sleep 60", "-INT", |_| {});
    assert_eq!(code, Some(130));
    assert!(doc.contains("\"worktree_removed\":true"), "{doc}");
    assert!(doc.contains("\"branch_removed\":true"), "{doc}");
    assert!(!world.tree("t1").exists());
    let branch = git(&world.repo, &["branch", "--list", "feat/int"]);
    assert!(branch.trim().is_empty(), "{branch}");
}

#[cfg(unix)]
#[test]
fn a_sigterm_kills_the_setup_group_before_the_tree_goes() {
    let world = World::new("sigterm");
    let (code, _, _) = interrupted_start(&world, "sleep 61.17 & wait", "-TERM", |_| {});
    assert_eq!(code, Some(130));
    assert!(!world.tree("t1").exists());
    let stray = Command::new("pgrep")
        .args(["-f", "sleep 61.17"])
        .output()
        .unwrap();
    assert!(
        stray.stdout.is_empty(),
        "a grandchild survived: {}",
        String::from_utf8_lossy(&stray.stdout)
    );
}

#[cfg(unix)]
#[test]
fn a_refused_removal_keeps_the_tree_and_names_the_recovery() {
    let world = World::new("sigint-locked");
    let (code, doc, said) = interrupted_start(&world, "sleep 60", "-INT", |w| {
        git(
            &w.repo,
            &["worktree", "lock", w.tree("t1").to_str().unwrap()],
        );
    });
    assert_eq!(code, Some(130));
    assert!(doc.contains("\"worktree_removed\":false"), "{doc}");
    assert!(
        said.contains("finish '") && said.contains("--abandon"),
        "{said}"
    );
    assert!(doc.contains("\"branch_removed\":false"), "{doc}");
    assert!(world.tree("t1").is_dir());
}

/// A fake `git` first on PATH: on `fetch` it spawns a sleeping grandchild,
/// writes its pid and sleeps; otherwise it execs the real git.
fn fake_fetching_git(world: &World) -> PathBuf {
    let real = String::from_utf8(Command::new("which").arg("git").output().unwrap().stdout)
        .unwrap()
        .trim()
        .to_string();
    let bin = world.top.join("fakebin");
    std::fs::create_dir_all(&bin).unwrap();
    let script = format!(
        "#!/bin/sh\nif [ \"$1\" = fetch ]; then\n  sleep 61 &\n  echo $! > '{pid}'\n  sleep 60\n  exit 0\nfi\nexec '{real}' \"$@\"\n",
        pid = world.top.join("grandchild.pid").display()
    );
    let fake = bin.join("git");
    std::fs::write(&fake, script).unwrap();
    let mut perms = std::fs::metadata(&fake).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o755);
    std::fs::set_permissions(&fake, perms).unwrap();
    bin
}

const SIGINT: i32 = 2;
const SIG_DFL: usize = 0;

extern "C" {
    fn signal(signum: i32, handler: usize) -> usize;
}

/// Restores SIGINT's default in the spawned binary. A shell that starts a job
/// with `&` (a non-interactive shell, no job control) hands SIGINT down as
/// ignored, and the binary keeps an inherited-ignored signal ignored on
/// purpose, so a test that sends it `kill -INT` would see the run carry on.
/// The tests own that disposition.
#[cfg(unix)]
fn default_sigint(command: &mut Command) {
    use std::os::unix::process::CommandExt as _;
    // SAFETY: the closure only calls `signal(2)`, which is async-signal-safe.
    unsafe {
        command.pre_exec(|| {
            if signal(SIGINT, SIG_DFL) == usize::MAX {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
}

/// Runs `args` of the worktree verb with the fake git first on PATH, waits for
/// the grandchild's pid file, sends SIGINT and returns the process's status,
/// its stderr and the grandchild's pid.
fn interrupted_fetch(
    world: &World,
    cwd: &Path,
    args: &[&str],
) -> (std::process::ExitStatus, String, i32) {
    use std::io::Read as _;
    use std::os::unix::process::ExitStatusExt as _;
    use std::process::Stdio;
    let bin = fake_fetching_git(world);
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut command = Command::new(BIN);
    default_sigint(&mut command);
    let mut child = command
        .current_dir(cwd)
        .arg("worktree")
        .args(args)
        .env("PATH", path)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("CLAUDE_CONFIG_DIR", world.top.join("config"))
        .env_remove("XDG_STATE_HOME")
        .env("GREENBELAY_PLAN_ROOT", &world.root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("runs");
    let pid_file = world.top.join("grandchild.pid");
    let mut pid = None;
    for _ in 0..200 {
        if let Some(found) = std::fs::read_to_string(&pid_file)
            .ok()
            .and_then(|text| text.trim().parse::<i32>().ok())
        {
            pid = Some(found);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let grandchild = pid.expect("the fake fetch never started");
    let sent = Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let status = child.wait().unwrap();
    let mut said = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut said)
        .unwrap();
    assert_eq!(status.signal(), Some(2), "{said}");
    (status, said, grandchild)
}

fn gone_within_five_seconds(pid: i32) -> bool {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while std::time::Instant::now() < until {
        // SAFETY: `kill` takes two integers; signal 0 only probes.
        if unsafe { kill(pid, 0) } != 0 {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    false
}

const FETCH_INTERRUPT_LINE: &str =
    "greenbelay worktree: interrupted; stopped the running git or board\n";

#[test]
fn a_sigint_during_start_fetch_stops_the_group_and_dies_by_the_signal() {
    let world = World::new("fetch-int-start");
    let args = ["start", "app", "t1", "--branch", "feat/int", "--json"];
    let (_, said, grandchild) = interrupted_fetch(&world, &world.root, &args);
    assert!(said.ends_with(FETCH_INTERRUPT_LINE), "{said}");
    assert!(
        gone_within_five_seconds(grandchild),
        "the grandchild survived"
    );
}

#[test]
fn a_sigint_during_finish_fetch_stops_the_group_and_dies_by_the_signal() {
    let world = World::new("fetch-int-finish");
    let tree = started_with_work(&world, "t1", "feat/int");
    let args = ["finish", tree.to_str().unwrap(), "--json"];
    let (_, said, grandchild) = interrupted_fetch(&world, &world.root, &args);
    assert!(said.ends_with(FETCH_INTERRUPT_LINE), "{said}");
    assert!(
        gone_within_five_seconds(grandchild),
        "the grandchild survived"
    );
}
