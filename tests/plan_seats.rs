//! `plan-panel --seats` and `--brief` through the real binary: the seat
//! prompts of a panel round and the shared brief (t11 of mechanical-verbs).

#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) {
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
}

struct World {
    root: PathBuf,
}

/// A plan whose one phase names a Rust file: seated from it.
const BODY: &str =
    "# Seat plan\n\n## Context\n\nThe work.\n\n## Phases\n\n- [ ] Phase 1 — `src/main.rs`\n";

impl World {
    fn new(name: &str) -> World {
        let root = std::env::temp_dir().join(format!(
            "greenbelay-plan-seats-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["repos", "claude", "plans"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::fs::write(root.join("global"), "").unwrap();
        std::fs::create_dir_all(root.join("claude/agents")).unwrap();
        std::fs::write(root.join("outside.rs"), "a\nb\nc\n").unwrap();
        World { root }
    }

    /// A repository cloned from a local origin, so `origin/HEAD` is set.
    fn repo(&self, name: &str, files: &[(&str, &str)]) -> PathBuf {
        let remote = self.root.join(format!("{name}.git"));
        let seed = self.root.join(format!("{name}-seed"));
        Command::new("git")
            .args(["init", "-q", "--bare", "-b", "main", "--template="])
            .arg(&remote)
            .output()
            .unwrap();
        std::fs::create_dir_all(&seed).unwrap();
        git(&seed, &["init", "-q", "-b", "main", "--template=", "."]);
        git(&seed, &["config", "user.email", "t@t"]);
        git(&seed, &["config", "user.name", "t"]);
        for (p, body) in files {
            let f = seed.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, body).unwrap();
        }
        std::os::unix::fs::symlink(self.root.join("outside.rs"), seed.join("link.rs")).unwrap();
        git(&seed, &["add", "."]);
        git(&seed, &["commit", "-qm", "c"]);
        git(
            &seed,
            &["push", "-q", &remote.display().to_string(), "main"],
        );
        let dir = self.root.join("repos").join(name);
        let out = Command::new("git")
            .args(["clone", "-q"])
            .arg(&remote)
            .arg(&dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        dir
    }

    fn rust_cli(&self) {
        self.repo(
            "tool",
            &[
                ("Cargo.toml", "[package]\nname = \"tool\"\n"),
                ("src/main.rs", "fn main() {}\n\n"),
            ],
        );
    }

    fn plan(&self, name: &str, body: &str) -> PathBuf {
        let p = self.root.join("plans").join(name);
        std::fs::write(&p, format!("{body}\n<!-- panel: repos=tool -->\n")).unwrap();
        p
    }

    fn bin(&self) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_greenbelay"));
        c.env("CLAUDE_CONFIG_DIR", self.root.join("claude"))
            .env_remove("XDG_STATE_HOME")
            .env("HOME", &self.root)
            .env("GIT_CONFIG_GLOBAL", self.root.join("global"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GREENBELAY_PLAN_ROOT", self.root.join("repos"))
            .env("GREENBELAY_GREENTOPO", self.root.join("no-such-greentopo"))
            .env_remove("GREENBELAY_OFF");
        c
    }

    fn run(&self, args: &[&str], plan: &Path) -> Output {
        self.bin()
            .arg("plan-panel")
            .args(args)
            .arg(plan)
            .output()
            .unwrap()
    }

    /// A stub `greentopo`: `relevant` ranks two keys, `resolve` answers.
    // A stub that hangs must `exec` its sleeper: the deadline kills the direct
    // child only, so a forked `sleep` would outlive the test.
    fn stub_greentopo(&self, extra: &str) -> PathBuf {
        let p = self.root.join("greentopo-stub");
        std::fs::write(
            &p,
            format!(
                "#!/bin/sh\n{extra}\ncase \"$1\" in\n relevant) printf 'advisory x\\n\\n   9.0  k.one  active  ADR-1  one\\n   8.0  k.two  active  ADR-2  two\\n';;\n resolve) printf 'active   ADR-9   verdict of %s\\n' \"$2\";;\nesac\n"
            ),
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}
fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

#[test]
fn each_seat_gets_its_block_and_the_fixed_tail() {
    let w = World::new("seats");
    w.rust_cli();
    let plan = w.plan("p.md", BODY);
    let listing = w.run(&[], &plan);
    assert_eq!(listing.status.code(), Some(0), "{listing:?}");
    let seat_lines: Vec<String> = out(&listing).lines().skip(1).map(str::to_string).collect();
    assert!(seat_lines.len() >= 3, "{seat_lines:?}");

    let o = w.run(&["--seats", "--round", "1"], &plan);
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    let text = out(&o);
    let headers: Vec<String> = text
        .lines()
        .filter(|l| l.starts_with("=== ") && l.ends_with(" ==="))
        .map(|l| l[4..l.len() - 4].to_string())
        .collect();
    assert_eq!(headers, seat_lines, "headers are the plan-panel seat lines");
    assert!(!text.contains("{shared brief}"));
    assert_eq!(text.matches("Round 1.\n").count(), seat_lines.len());
    assert_eq!(
        text.matches("Open at most 10 more files or 1,500 lines. Follow your output contract.\n")
            .count(),
        seat_lines.len()
    );
    assert!(!text.contains('\x1b'));

    // Each section's block lines are what `plan-sha --block` prints for the seat.
    for line in &seat_lines {
        let flags: Vec<&str> = line.split_whitespace().skip(1).collect();
        let want = w
            .bin()
            .args(["plan-sha", "--block"])
            .args(&flags)
            .arg(&plan)
            .output()
            .unwrap();
        assert_eq!(want.status.code(), Some(0), "{want:?}");
        let want = out(&want);
        assert!(want.starts_with("<<<PLAN"), "{want}");
        let section = text
            .split("=== ")
            .find(|s| s.starts_with(&format!("{line} ===\n")))
            .unwrap();
        assert!(
            section.contains(&want),
            "{line}: section lacks its block\n{section}\nwant\n{want}"
        );
    }

    let two = out(&w.run(&["--seats", "--round", "2"], &plan));
    assert_eq!(two.matches("Round 2.\n").count(), seat_lines.len());
    assert_eq!(
        two.matches("Answer resolved / not resolved / new blocker for each.\n")
            .count(),
        seat_lines.len()
    );
    assert_eq!(
        two.matches("Follow your output contract.\n").count(),
        seat_lines.len()
    );
}

#[test]
fn an_open_choice_exits_3_with_one_json_line_and_changes_nothing() {
    let w = World::new("open");
    w.rust_cli();
    let plan = w.plan("p.md", BODY);
    // The first run assigns the plan-id; after it the file is stable.
    let first = w.run(&["--seats"], &plan);
    assert_eq!(first.status.code(), Some(3), "{first:?}");
    let bytes = std::fs::read(&plan).unwrap();
    assert_eq!(out(&first), "{\"open\":\"round\",\"suggest\":1}\n");
    assert!(
        err(&first).contains("plan-panel --seats --round 1"),
        "{}",
        err(&first)
    );
    let again = w.run(&["--seats"], &plan);
    assert_eq!(again.status.code(), Some(3));
    assert_eq!(std::fs::read(&plan).unwrap(), bytes, "plan rewritten");

    let terms = w.run(&["--seats", "--round", "1", "--brief"], &plan);
    assert_eq!(terms.status.code(), Some(3), "{terms:?}");
    assert_eq!(out(&terms), "{\"open\":\"terms\"}\n");
    assert!(err(&terms).contains("--terms"));
    assert_eq!(std::fs::read(&plan).unwrap(), bytes);
}

#[test]
fn usage_errors_exit_2_naming_the_flag() {
    let w = World::new("usage");
    w.rust_cli();
    let plan = w.plan("p.md", BODY);
    for (args, said) in [
        (vec!["--seats", "--round", "3"], "no round 3"),
        (vec!["--seats", "--round", "x"], "--round x"),
        (
            vec!["--seats", "--code-review", "--round", "1"],
            "excludes --code-review",
        ),
        (
            vec!["--seats", "--round", "1", "--write-comment"],
            "--seats excludes --code-review, --write-comment",
        ),
        (
            vec!["--seats", "--round", "1", "--adds=cli"],
            "--seats excludes",
        ),
        (
            vec!["--seats", "--round", "1", "--terms", "a"],
            "--terms needs --brief",
        ),
        (vec!["--round", "1"], "--round needs --seats"),
        (vec!["--brief"], "--brief needs --seats"),
        (vec!["--terms", "a"], "--terms needs --seats"),
        (vec!["--seats", "--rond", "1"], "unknown option --rond"),
    ] {
        let o = w.run(&args, &plan);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {o:?}");
        assert!(err(&o).contains(said), "{args:?}: {}", err(&o));
        assert_eq!(out(&o), "", "{args:?}");
    }
}

#[test]
fn a_terms_value_may_start_with_a_dash_and_the_brief_is_stable() {
    let w = World::new("brief");
    w.rust_cli();
    let stub = w.stub_greentopo("");
    let plan = w.plan(
        "p.md",
        "# Seat plan\n\n## Phases\n\n- [ ] Phase 1 — `src/main.rs`, `src/missing.rs` and `link.rs`\n",
    );
    let run = || {
        let mut c = w.bin();
        c.env("GREENBELAY_GREENTOPO", &stub);
        let o = c
            .args([
                "plan-panel",
                "--seats",
                "--round",
                "1",
                "--brief",
                "--terms",
                "-dash words",
            ])
            .arg(&plan)
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(0), "{o:?}");
        o
    };
    let (a, b) = (run(), run());
    assert_eq!(out(&a), out(&b), "the brief is stable");
    let text = out(&a);
    assert!(
        text.starts_with("=== shared brief ===\nPanel: repos=tool "),
        "{text}"
    );
    assert!(
        text.contains("Top level of tool (origin/HEAD):\nCargo.toml link.rs src\n"),
        "{text}"
    );
    assert!(
        text.contains("- k.one: active   ADR-9   verdict of k.one\n"),
        "{text}"
    );
    assert!(text.contains("- k.two: "), "{text}");
    assert!(text.contains("tool/src/main.rs: 2 lines\n"), "{text}");
    // A symlink that leaves the repository prints a gap and none of its content.
    assert!(!text.contains("link.rs: 3 lines"));
    assert!(
        text.contains("unavailable: file: link.rs: outside repository\n"),
        "{text}"
    );
    assert!(
        text.contains("unavailable: file: src/missing.rs: not found in tool\n"),
        "{text}"
    );
    assert!(
        err(&a).contains("unavailable: file: link.rs"),
        "{}",
        err(&a)
    );
    // One slot per seat; one header per seat plus the brief's.
    let seats = text.matches("{shared brief}\n").count();
    let headers = text
        .lines()
        .filter(|l| l.starts_with("=== ") && l.ends_with(" ==="))
        .count();
    assert_eq!(headers, seats + 1);
    assert!(!text.contains('\x1b'));
}

#[test]
fn an_absent_or_hung_source_is_a_gap_and_never_a_failure() {
    let w = World::new("gaps");
    w.rust_cli();
    let plan = w.plan("p.md", BODY);
    let o = w.run(
        &["--seats", "--round", "1", "--brief", "--terms", "x"],
        &plan,
    );
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    assert!(
        out(&o).contains("unavailable: greentopo relevant: "),
        "{}",
        out(&o)
    );

    let hang = w.stub_greentopo("exec sleep 20");
    let started = std::time::Instant::now();
    let o = w
        .bin()
        .env("GREENBELAY_GREENTOPO", &hang)
        .env("GREENBELAY_BRIEF_DEADLINE_MS", "300")
        .args([
            "plan-panel",
            "--seats",
            "--round",
            "1",
            "--brief",
            "--terms",
            "x",
        ])
        .arg(&plan)
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
    assert!(
        out(&o).contains("unavailable: greentopo relevant: "),
        "{}",
        out(&o)
    );

    // No `origin/HEAD`: the top level is a gap, not a failure.
    let dir = w.root.join("repos/tool");
    git(&dir, &["remote", "set-head", "origin", "-d"]);
    let o = w.run(
        &["--seats", "--round", "1", "--brief", "--terms", "x"],
        &plan,
    );
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    assert!(
        out(&o).contains("unavailable: git ls-tree tool: "),
        "{}",
        out(&o)
    );
}

#[test]
fn a_greentopo_that_hangs_on_every_resolve_ends_within_the_total_deadline() {
    let world = World::new("total");
    world.rust_cli();
    let plan = world.plan("p.md", BODY);
    // `relevant` answers at once; each `resolve` would take its whole 10 s.
    let hang = world.stub_greentopo("[ \"$1\" = resolve ] && exec sleep 20");
    let started = std::time::Instant::now();
    let output = world
        .bin()
        .env("GREENBELAY_GREENTOPO", &hang)
        .env("GREENBELAY_BRIEF_TOTAL_DEADLINE_MS", "1000")
        .args([
            "plan-panel",
            "--seats",
            "--round",
            "1",
            "--brief",
            "--terms",
            "x",
        ])
        .arg(&plan)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(
        started.elapsed() < std::time::Duration::from_secs(8),
        "{:?}",
        started.elapsed()
    );
    let text = out(&output);
    for key in ["k.one", "k.two"] {
        assert!(
            text.contains(&format!("unavailable: greentopo resolve {key}: ")),
            "{text}"
        );
        assert!(
            err(&output).contains(&format!("unavailable: greentopo resolve {key}: ")),
            "{}",
            err(&output)
        );
    }
    let line = |key: &str| {
        text.lines()
            .find(|l| l.starts_with(&format!("unavailable: greentopo resolve {key}: ")))
            .unwrap_or_default()
            .to_string()
    };
    // The command in flight at the total reports its own timeout; later ones are not tried.
    assert!(
        line("k.one").starts_with("unavailable: greentopo resolve k.one: "),
        "{text}"
    );
    assert!(!line("k.one").contains("total deadline exceeded"), "{text}");
    assert_eq!(
        line("k.two"),
        "unavailable: greentopo resolve k.two: total deadline exceeded",
        "{text}"
    );
}

#[test]
fn a_zero_or_huge_total_deadline_knob_is_a_gap_or_the_ceiling_and_never_a_panic() {
    let world = World::new("total0");
    world.rust_cli();
    let plan = world.plan("p.md", BODY);
    let stub = world.stub_greentopo("");
    let run = |ms: &str| {
        world
            .bin()
            .env("GREENBELAY_GREENTOPO", &stub)
            .env("GREENBELAY_BRIEF_TOTAL_DEADLINE_MS", ms)
            .args([
                "plan-panel",
                "--seats",
                "--round",
                "1",
                "--brief",
                "--terms",
                "x",
            ])
            .arg(&plan)
            .output()
            .unwrap()
    };
    let output = run("0");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(
        out(&output).contains("unavailable: greentopo relevant: total deadline exceeded"),
        "{}",
        out(&output)
    );
    assert!(
        out(&output).contains("unavailable: git ls-tree tool: total deadline exceeded"),
        "{}",
        out(&output)
    );
    let output = run("18446744073709551615");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(out(&output).contains("- k.one: "), "{}", out(&output));
}

#[test]
fn a_dash_value_for_terms_is_not_a_request_for_help_and_a_closed_pipe_is_quiet() {
    let w = World::new("pipe");
    w.rust_cli();
    let plan = w.plan("p.md", BODY);
    let o = w.run(
        &["--seats", "--round", "1", "--brief", "--terms", "-h"],
        &plan,
    );
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    assert!(out(&o).starts_with("=== shared brief ==="), "{}", out(&o));

    // stdout closed before the verb writes: no panic text, no failure.
    let mut child = w
        .bin()
        .args(["plan-panel", "--seats", "--round", "1"])
        .arg(&plan)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let o = child.wait_with_output().unwrap();
    // Quiet either way: a clean exit, or the shell's own SIGPIPE death.
    use std::os::unix::process::ExitStatusExt;
    assert!(
        o.status.code() == Some(0) || o.status.signal() == Some(13),
        "{o:?}"
    );
    assert!(err(&o).is_empty(), "{}", err(&o));
}

#[test]
fn more_keys_than_the_cap_print_a_truncated_gap() {
    let w = World::new("cap");
    w.rust_cli();
    let plan = w.plan("p.md", BODY);
    let stub = w.root.join("many");
    std::fs::write(
        &stub,
        "#!/bin/sh\ncase \"$1\" in\n relevant) [ \"$2\" = --top ] || exit 9; i=0; while [ $i -lt \"$3\" ]; do printf '   9.0  k.n%s  active  ADR-1  x\\n' $i; i=$((i+1)); done;;\n resolve) printf 'active   ADR-9   v\\n';;\nesac\n",
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    let o = w
        .bin()
        .env("GREENBELAY_GREENTOPO", &stub)
        .args([
            "plan-panel",
            "--seats",
            "--round",
            "1",
            "--brief",
            "--terms",
            "x",
        ])
        .arg(&plan)
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    let text = out(&o);
    assert_eq!(text.matches("- k.n").count(), 20, "{text}");
    assert!(
        text.contains("unavailable: greentopo relevant: truncated\n"),
        "{text}"
    );
}

#[test]
fn the_parser_reads_dashes_and_unknown_flags_the_same_on_every_path() {
    let world = World::new("dashes");
    world.rust_cli();
    let plan = world.plan("p.md", BODY);
    let run = |args: &[&str]| world.bin().arg("plan-panel").args(args).output().unwrap();
    let plan_path = plan.to_str().unwrap();
    // An unknown option: exit 2, the cause first, the usage after, stdout empty.
    for args in [
        vec!["--rond", "x", plan_path],
        vec!["-x", plan_path],
        vec!["--seats", "--rond", "x", plan_path],
        vec!["--seats", "-x", plan_path],
        vec!["--seats=1", plan_path],
        vec!["--rond", "--code-review", "--seats", plan_path],
    ] {
        let o = run(&args);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {o:?}");
        let e = err(&o);
        assert!(
            e.starts_with("greenbelay: plan-panel: unknown option"),
            "{args:?}: {e}"
        );
        assert!(e.contains("\n\nusage:"), "{args:?}: {e}");
        assert!(
            e.contains("`-` is a file name, never standard input"),
            "{e}"
        );
        assert_eq!(out(&o), "", "{args:?}");
    }
    // Help wins over a problem, and a value of a valued flag is never help.
    for args in [
        vec!["--rond", "--help"],
        vec!["-h", "--rond"],
        vec!["--seats", "-h", "-x"],
    ] {
        let o = run(&args);
        assert_eq!(o.status.code(), Some(0), "{args:?}: {o:?}");
        assert!(out(&o).starts_with("usage:"), "{args:?}");
    }
    for (args, said) in [
        (vec!["--terms", "-h", plan_path], "--terms needs --seats"),
        (vec!["--terms", "--", plan_path], "--terms needs --seats"),
        (
            vec!["-C", "-h", plan_path],
            "-C and --base need --code-review",
        ),
    ] {
        let o = run(&args);
        // The value was consumed, the plan read as the operand: only the mode check speaks.
        assert_eq!(o.status.code(), Some(2), "{args:?}: {o:?}");
        assert!(!out(&o).starts_with("usage:"), "{args:?}: {o:?}");
        assert!(err(&o).contains(said), "{args:?}: {}", err(&o));
    }
    // `--` ends the options on both paths; `-` is an operand, never help or stdin.
    for args in [
        vec!["--", "--help"],
        vec!["--seats", "--round", "1", "--", "--help"],
        vec!["-"],
        vec!["--seats", "--round", "1", "-"],
        vec!["--seats", "--round", "1", "--", "-"],
    ] {
        let o = run(&args);
        assert_eq!(o.status.code(), Some(1), "{args:?}: {o:?}");
        assert_eq!(out(&o), "", "{args:?}");
        assert!(!err(&o).contains("usage:"), "{args:?}: {}", err(&o));
    }
    // Error precedence: the mode conflict still speaks before a bad round.
    let o = run(&["--seats", "--code-review", "--round", "3", plan_path]);
    assert_eq!(o.status.code(), Some(2));
    assert!(err(&o).contains("--seats excludes"), "{}", err(&o));
    let o = run(&["--seats", "--round", "3", plan_path]);
    assert!(err(&o).contains("no round 3"), "{}", err(&o));
    let o = run(&["--round", "3", plan_path]);
    assert!(err(&o).contains("--round needs --seats"), "{}", err(&o));
    // `-C<dir>` attached still parses (it needs --code-review, so no other error).
    let o = run(&["--seats", "-Cdir", plan_path]);
    assert!(err(&o).contains("--seats excludes"), "{}", err(&o));
}

fn seats_run(w: &World, stub: &Path, plan: &Path) -> Output {
    w.bin()
        .env("GREENBELAY_GREENTOPO", stub)
        .args([
            "plan-panel",
            "--seats",
            "--round",
            "1",
            "--brief",
            "--terms",
            "x",
        ])
        .arg(plan)
        .output()
        .unwrap()
}

#[test]
fn a_slot_spelling_in_a_verdict_is_defused_in_the_brief_only() {
    let w = World::new("slot");
    w.rust_cli();
    let plan = w.plan("p.md", BODY);
    let stub = w.stub_greentopo("");
    std::fs::write(
        &stub,
        "#!/bin/sh\ncase \"$1\" in\n relevant) printf '   9.0  k.one  active  ADR-1  one\\n';;\n resolve) printf 'active   ADR-9   see {shared brief} here\\n';;\nesac\n",
    )
    .unwrap();
    let o = seats_run(&w, &stub, &plan);
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    let text = out(&o);
    let headers = text.lines().filter(|l| l.starts_with("=== ")).count();
    assert!(text.starts_with("=== shared brief ===\n"), "{text}");
    let seats = headers - 1;
    assert!(seats >= 1, "{text}");
    assert_eq!(text.matches("{shared brief}").count(), seats, "{text}");
    assert!(text.contains("see [shared brief] here"), "{text}");
}

#[test]
fn an_unreadable_file_is_unreadable_and_a_path_through_a_file_is_not_found() {
    use std::os::unix::fs::PermissionsExt;
    let w = World::new("unreadable");
    let repo = w.repo(
        "tool",
        &[
            ("Cargo.toml", "[package]\nname = \"tool\"\n"),
            ("src/main.rs", "fn main() {}\n"),
            ("src/secret.rs", "x\n"),
        ],
    );
    let secret = repo.join("src/secret.rs");
    std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::File::open(&secret).is_ok() {
        std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o644)).unwrap();
        return;
    }
    let body = "# Seat plan\n\n## Phases\n\n- [ ] Phase 1 — `src/main.rs`, `src/secret.rs`, `src/main.rs/x.rs`\n";
    let plan = w.plan("p.md", body);
    let o = seats_run(&w, &w.root.join("no-such-greentopo"), &plan);
    std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o644)).unwrap();
    let text = out(&o);
    assert!(
        text.contains("unavailable: file: tool/src/secret.rs: unreadable: "),
        "{text}"
    );
    assert!(!text.contains("src/secret.rs: not found"), "{text}");
    assert!(
        text.contains("unavailable: file: src/main.rs/x.rs: not found"),
        "{text}"
    );
}

#[test]
fn a_dash_key_is_a_gap_and_never_reaches_resolve() {
    let w = World::new("dashkey");
    w.rust_cli();
    let plan = w.plan("p.md", BODY);
    let log = w.root.join("argv.log");
    let stub = w.root.join("dash");
    std::fs::write(
        &stub,
        format!(
            "#!/bin/sh\necho \"$*\" >> {}\ncase \"$1\" in\n relevant) printf '   9.0  -h  active  ADR-1  one\\n   8.0  k.one  active  ADR-2  two\\n';;\n resolve) printf 'active   ADR-9   verdict of %s\\n' \"$2\";;\nesac\n",
            log.display()
        ),
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    let o = seats_run(&w, &stub, &plan);
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    let text = out(&o);
    assert!(
        text.contains("unavailable: greentopo resolve \"-h\": starts with \"-\", not passed\n"),
        "{text}"
    );
    assert!(
        text.contains("- k.one: active   ADR-9   verdict of k.one"),
        "{text}"
    );
    let logged = std::fs::read_to_string(&log).unwrap();
    assert!(!logged.contains("resolve -h"), "{logged}");
    assert!(logged.contains("resolve k.one"), "{logged}");
}

#[test]
fn an_open_choice_on_a_closed_stdout_exits_3_without_a_panic() {
    let w = World::new("openpipe");
    w.rust_cli();
    let plan = w.plan("p.md", BODY);
    let mut child = w
        .bin()
        .args(["plan-panel", "--seats"])
        .arg(&plan)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let o = child.wait_with_output().unwrap();
    use std::os::unix::process::ExitStatusExt;
    assert!(
        o.status.code() == Some(3) || o.status.signal() == Some(13),
        "{o:?}"
    );
    assert!(!err(&o).contains("panicked"), "{}", err(&o));
    // Killed while writing the line: the rerun hint after it never printed.
    if o.status.signal() == Some(13) {
        assert!(!err(&o).contains("is yours"), "{}", err(&o));
    }
}
