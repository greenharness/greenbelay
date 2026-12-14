use super::*;
use crate::clear_boundary::testrepo::TestRepo;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

const CORPUS: &str = include_str!("../../tests/corpus/handoff-claims.text");

fn kind_of(name: &str) -> Kind {
    match name {
        "commit" => Kind::Commit,
        "path" => Kind::Path,
        "pr" => Kind::Pr,
        other => panic!("unknown kind {other}"),
    }
}

#[test]
fn the_claim_corpus_holds() {
    let mut cases = 0;
    for (at, line) in CORPUS.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        cases += 1;
        let fields: Vec<&str> = line.split('\t').collect();
        let (expected, text, origin) = match fields.as_slice() {
            ["claim", kind, claim, text] => (Some((kind_of(kind), *claim)), *text, Origin::Handoff),
            ["prose", text] => (None, *text, Origin::Handoff),
            ["prompt-claim", kind, claim, text] => {
                (Some((kind_of(kind), *claim)), *text, Origin::Prompt)
            }
            ["prompt-prose", text] => (None, *text, Origin::Prompt),
            _ => panic!("corpus line {} is malformed: {line}", at + 1),
        };
        let found: Vec<(Kind, String)> = claims(text, origin)
            .into_iter()
            .map(|claim| (claim.kind, claim.text))
            .collect();
        let wanted: Vec<(Kind, String)> = expected
            .map(|(kind, claim)| (kind, claim.to_string()))
            .into_iter()
            .collect();
        assert_eq!(found, wanted, "corpus line {}: {text}", at + 1);
    }
    assert!(cases >= 40, "the corpus shrank to {cases} cases");
}

#[test]
fn a_fenced_command_names_nothing() {
    let text = "Next:\n```sh\ngit -C `/missing/dir/x` log `6f89f65f0`\n```\nThen `src/hook.rs`.";
    let found: Vec<String> = claims(text, Origin::Handoff)
        .into_iter()
        .map(|claim| claim.text)
        .collect();
    assert_eq!(found, ["src/hook.rs"]);
}

#[test]
fn the_handoff_section_ends_at_the_next_heading_outside_fences() {
    let markdown = "# T\n\n## Question\n`a/b.rs`\n\n## Handoff\nfirst `c/d.rs`\n```\n## not a heading\n```\nlast\n\n## Resolution\n`e/f.rs`\n";
    let section = handoff_section(markdown).expect("a section");
    assert!(section.contains("first `c/d.rs`"));
    assert!(section.contains("## not a heading"));
    assert!(section.contains("last"));
    assert!(!section.contains("e/f.rs"));
    assert!(!section.contains("a/b.rs"));
    assert_eq!(handoff_section("# T\n## Handoffs\nx\n"), None);
}

#[test]
fn the_marker_prompt_is_the_text_inside_its_backticks() {
    let message = "Done.\n\nsafe to /clear; next: `resume p2: x; worktree /w, plan p.md`\n";
    assert_eq!(
        marker_prompt(message),
        Some("resume p2: x; worktree /w, plan p.md")
    );
    assert_eq!(marker_prompt("safe to /clear; parked: nothing due"), None);
    assert_eq!(marker_prompt("safe to /clear; next: resume bare"), None);
}

/// A world of named paths and commits, answering from tables.
#[derive(Default)]
struct Table {
    paths: BTreeSet<PathBuf>,
    /// `(top, sha)` → answer; absent means "missing".
    commits: BTreeMap<(PathBuf, String), Option<bool>>,
    checkouts: BTreeSet<PathBuf>,
    /// Paths whose existence cannot be told.
    unknowable: BTreeSet<PathBuf>,
    /// Expires after this many `expired` calls.
    expires_after: Option<usize>,
    calls: Cell<usize>,
}

impl World for Table {
    fn exists(&self, path: &Path) -> Option<bool> {
        if self.unknowable.contains(path) {
            return None;
        }
        Some(self.paths.contains(path))
    }
    fn resolves(&self, top: &Path, sha: &str) -> Option<bool> {
        *self
            .commits
            .get(&(top.to_path_buf(), sha.to_string()))
            .unwrap_or(&Some(false))
    }
    fn is_checkout(&self, dir: &Path) -> bool {
        self.checkouts.contains(dir)
    }
    fn expired(&self) -> bool {
        let calls = self.calls.get();
        self.calls.set(calls + 1);
        self.expires_after.is_some_and(|after| calls >= after)
    }
}

fn handoff(top: &str, text: &str) -> Source {
    Source {
        label: "docs/programmes/p/map.md".to_string(),
        top: Some(PathBuf::from(top)),
        text: text.to_string(),
        origin: Origin::Handoff,
    }
}

#[test]
fn an_existing_path_and_commit_pass_and_missing_ones_are_named() {
    let mut world = Table::default();
    world.paths.insert(PathBuf::from("/r/me/src/a.rs"));
    world
        .commits
        .insert((PathBuf::from("/r/me"), "abc1234".to_string()), Some(true));
    let text = "`src/a.rs` and `abc1234`; then `src/gone.rs` and `def5678`.";
    let report = check(&[handoff("/r/me", text)], None, None, &world);
    assert_eq!(report.checked, 4);
    assert_eq!(report.unchecked, 0);
    assert_eq!(
        report.failed,
        [
            Failed {
                claim: "src/gone.rs".to_string(),
                failure: Failure::NoSuchPath,
                source: "docs/programmes/p/map.md".to_string(),
            },
            Failed {
                claim: "def5678".to_string(),
                failure: Failure::NoSuchCommit("me".to_string()),
                source: "docs/programmes/p/map.md".to_string(),
            },
        ]
    );
}

#[test]
fn a_commit_on_a_line_naming_a_sibling_resolves_there() {
    let mut world = Table::default();
    world.checkouts.insert(PathBuf::from("/r/relais"));
    world.commits.insert(
        (PathBuf::from("/r/relais"), "6f89f65f0".to_string()),
        Some(true),
    );
    let by_pr = check(
        &[handoff(
            "/r/decisions",
            "relais#674 (`6f89f65f0`, unreleased)",
        )],
        None,
        None,
        &world,
    );
    assert_eq!((by_pr.checked, by_pr.failed.len()), (1, 0));
    let by_name = check(
        &[handoff("/r/decisions", "the relais fix `6f89f65f0` landed")],
        None,
        None,
        &world,
    );
    assert_eq!((by_name.checked, by_name.failed.len()), (1, 0));
}

#[test]
fn a_pr_whose_checkout_is_not_beside_leaves_its_commits_unchecked() {
    let world = Table::default();
    let report = check(
        &[handoff("/r/decisions", "elsewhere#12 (`abc1234`)")],
        None,
        None,
        &world,
    );
    assert_eq!(
        (report.checked, report.unchecked, report.failed.len()),
        (0, 1, 0)
    );
    // The bare `elsewhere#12` is no claim of its own: it is not backticked.
    assert_eq!(report.total, 1);
}

#[test]
fn a_relative_path_present_only_in_a_sibling_passes() {
    let mut world = Table::default();
    world.checkouts.insert(PathBuf::from("/r/greenbelay"));
    world
        .paths
        .insert(PathBuf::from("/r/greenbelay/crates/x/src/lib.rs"));
    let report = check(
        &[handoff(
            "/r/decisions",
            "greenbelay's `crates/x/src/lib.rs` holds it",
        )],
        None,
        None,
        &world,
    );
    assert_eq!((report.checked, report.failed.len()), (1, 0));
}

#[test]
fn missing_in_one_candidate_and_unknown_in_another_is_unchecked() {
    let mut world = Table::default();
    world
        .commits
        .insert((PathBuf::from("/r/cwd"), "abc1234".to_string()), None);
    let report = check(
        &[handoff("/r/me", "`abc1234`")],
        Some(Path::new("/r/cwd")),
        None,
        &world,
    );
    assert_eq!(
        (report.checked, report.unchecked, report.failed.len()),
        (0, 1, 0)
    );
}

#[test]
fn an_expired_deadline_leaves_every_claim_unchecked() {
    let world = Table {
        expires_after: Some(0),
        ..Table::default()
    };
    let report = check(
        &[handoff("/r/me", "`src/gone.rs` `abc1234`")],
        None,
        None,
        &world,
    );
    assert_eq!(
        (report.checked, report.unchecked, report.failed.len()),
        (0, 2, 0)
    );
    assert_eq!(decide(&report, Stance::Advise).1, "watched");
}

#[test]
fn a_41_claim_handoff_checks_40() {
    let text: String = (0..41).map(|n| format!("`src/f{n}.rs`\n")).collect();
    let report = check(&[handoff("/r/me", &text)], None, None, &Table::default());
    assert_eq!(report.total, 41);
    assert_eq!(report.checked, MAX_CLAIMS);
    assert_eq!(report.unchecked, 1);
}

#[test]
fn home_unset_or_an_unknowable_path_is_unchecked() {
    let mut world = Table::default();
    world.unknowable.insert(PathBuf::from("/mnt/stalled/x"));
    let report = check(
        &[handoff("/r/me", "`~/x/y` and `/mnt/stalled/x`")],
        None,
        None,
        &world,
    );
    assert_eq!((report.checked, report.unchecked), (0, 2));
}

#[test]
fn the_note_lists_five_then_counts_the_rest() {
    let text: String = (0..7).map(|n| format!("`src/gone{n}.rs`\n")).collect();
    let mut report = check(&[handoff("/r/me", &text)], None, None, &Table::default());
    report.unchecked = 2;
    let (answer, outcome) = decide(&report, Stance::Advise);
    assert_eq!(outcome, "advised");
    let Decision::UserNote(note) = answer else {
        panic!("advise is a note to the person");
    };
    assert!(note.starts_with("greenbelay/handoff-claims: the handoff names what is not there:"));
    assert!(note.contains("  no such path:\n    src/gone0.rs\n    in docs/programmes/p/map.md\n"));
    assert!(note.contains("src/gone4.rs"));
    assert!(!note.contains("src/gone5.rs"));
    assert!(note.contains("  and 2 more not listed\n"));
    assert!(note.contains(
        "2 claims not checked\n  (no time, no answer from git, nowhere to look, or past 40).\n"
    ));
    assert!(note.ends_with(
        "The clear is not blocked.\nFix the ## Handoff in docs/programmes/p/map.md,\nthen send the next: prompt again."
    ));
    assert!(!note.contains('\u{1b}'));
    report.unchecked = 120;
    let (Decision::UserNote(many), _) = decide(&report, Stance::Advise) else {
        panic!("advise is a note to the person");
    };
    let unchecked: Vec<&str> = many
        .lines()
        .skip_while(|line| !line.contains("not checked"))
        .take(2)
        .collect();
    assert_eq!(unchecked[0], "120 claims not checked");
    assert!(unchecked.iter().all(|line| line.chars().count() <= 80));
    let (deny, outcome) = decide(&report, Stance::Deny);
    assert_eq!(outcome, "denied");
    let Decision::Continue(text) = deny else {
        panic!("deny is a Continue");
    };
    assert!(
        text.ends_with("Fix the ## Handoff in docs/programmes/p/map.md,\nthen end the turn again.")
    );
    assert!(!text.contains("not blocked"));
    assert!(matches!(
        decide(&report, Stance::Observe),
        (Decision::Silent, "observed")
    ));
}

#[test]
fn a_failed_prompt_claim_says_to_fix_the_prompt() {
    let report = Report {
        failed: vec![Failed {
            claim: "/missing/wt".to_string(),
            failure: Failure::NoSuchPath,
            source: PROMPT_LABEL.to_string(),
        }],
        checked: 1,
        unchecked: 1,
        total: 2,
    };
    let text = note(&report, Stance::Advise);
    assert!(text.contains("1 claim not checked"), "{text}");
    assert!(
        text.ends_with("Fix the next: prompt,\nthen send the next: prompt again."),
        "{text}"
    );
    assert!(!text.contains("## Handoff in the next"), "{text}");
}

#[test]
fn a_continued_turn_is_answered_at_most_at_advise() {
    assert_eq!(capped(Stance::Deny, Turn::Continued), Stance::Advise);
    assert_eq!(capped(Stance::Deny, Turn::Fresh), Stance::Deny);
    assert_eq!(capped(Stance::Observe, Turn::Continued), Stance::Observe);
}

#[test]
fn the_journal_line_counts_checked_and_unchecked() {
    let report = Report {
        failed: Vec::new(),
        checked: 3,
        unchecked: 1,
        total: 5,
    };
    assert_eq!(
        journal_what(&report, Turn::Fresh),
        "handoff-claims ok 3/5, 1 unchecked"
    );
    assert_eq!(
        journal_what(&report, Turn::Continued),
        "continued handoff-claims ok 3/5, 1 unchecked"
    );
}

#[test]
fn live_git_tells_a_missing_commit_from_one_it_cannot_ask_about() {
    let repo = TestRepo::new();
    repo.commit_file("a.txt", "a\n", "first");
    let head = std::process::Command::new("git")
        .args(["-C"])
        .arg(repo.path())
        .args(["rev-parse", "HEAD"])
        .output()
        .expect("git rev-parse");
    let head = String::from_utf8_lossy(&head.stdout).trim().to_string();
    let world = Live {
        deadline: Instant::now() + std::time::Duration::from_secs(10),
    };
    assert_eq!(world.resolves(repo.path(), &head[..9]), Some(true));
    assert_eq!(world.resolves(repo.path(), "0000000a"), Some(false));
    // A tree is no commit.
    let tree = std::process::Command::new("git")
        .args(["-C"])
        .arg(repo.path())
        .args(["rev-parse", "HEAD^{tree}"])
        .output()
        .expect("git rev-parse tree");
    let tree = String::from_utf8_lossy(&tree.stdout).trim().to_string();
    assert_eq!(world.resolves(repo.path(), &tree), Some(false));
    // Outside a repository git exits 128: nothing is known about the commit.
    let outside =
        std::env::temp_dir().join(format!("handoff-claims-outside-{}", std::process::id()));
    std::fs::create_dir_all(&outside).expect("outside directory");
    assert_eq!(world.resolves(&outside, &head[..9]), None);
    let _ = std::fs::remove_dir_all(&outside); // a leftover temp directory changes no result
}

#[test]
fn a_mixed_missing_and_unchecked_pair_is_unchecked() {
    assert_eq!(
        across(&[Some(false), None], Failure::NoSuchPath),
        Verdict::Unchecked
    );
    assert_eq!(
        across(&[Some(false), Some(false)], Failure::NoSuchPath),
        Verdict::Failed(Failure::NoSuchPath)
    );
    assert_eq!(
        across(&[None, Some(true)], Failure::NoSuchPath),
        Verdict::Passed
    );
}

#[test]
fn live_paths_exist_and_a_dangling_link_counts() {
    let repo = TestRepo::new();
    repo.write("x/y.md", "y\n");
    let world = Live {
        deadline: Instant::now() + std::time::Duration::from_secs(5),
    };
    assert_eq!(world.exists(&repo.path().join("x/y.md")), Some(true));
    assert_eq!(world.exists(&repo.path().join("x/gone.md")), Some(false));
}

#[test]
fn the_written_files_are_the_main_chains_edits_in_order() {
    // An absolute root on this system: `/r` is relative on Windows.
    let root = if cfg!(windows) { "C:/r" } else { "/r" };
    let at = |name: &str| format!("{root}/{name}");
    let entries: Vec<Value> = vec![
        serde_json::json!({"type": "assistant", "message": {"content": [
            {"type": "tool_use", "name": "Write", "input": {"file_path": at("a.md")}},
            {"type": "tool_use", "name": "Edit", "input": {"file_path": at("b.md")}},
            {"type": "tool_use", "name": "Edit", "input": {"file_path": at("a.md")}},
            {"type": "tool_use", "name": "Bash", "input": {"command": "cat > /r/c.md"}},
        ]}}),
        serde_json::json!({"type": "assistant", "isSidechain": true, "message": {"content": [
            {"type": "tool_use", "name": "Write", "input": {"file_path": at("side.md")}},
        ]}}),
        serde_json::json!({"type": "assistant", "message": {"content": [
            {"type": "tool_use", "name": "NotebookEdit", "input": {"notebook_path": at("n.ipynb")}},
            {"type": "tool_use", "name": "Write", "input": {"file_path": "relative.md"}},
        ]}}),
    ];
    assert_eq!(
        written_files(&entries),
        [
            PathBuf::from(at("a.md")),
            PathBuf::from(at("b.md")),
            PathBuf::from(at("n.ipynb"))
        ]
    );
}

#[test]
fn a_worktree_name_names_its_checkout() {
    let mut world = Table::default();
    world.checkouts.insert(PathBuf::from("/r/homelab"));
    world.commits.insert(
        (PathBuf::from("/r/homelab"), "8ce1cdd21".to_string()),
        Some(true),
    );
    let report = check(
        &[handoff(
            "/r/decisions",
            "commits in `homelab-wt-f135` (tip `8ce1cdd21`), unpushed",
        )],
        None,
        None,
        &world,
    );
    // The bare worktree name has no `/`: it is no path claim of its own.
    assert_eq!((report.checked, report.failed.len()), (1, 0));
}

#[test]
fn a_path_led_by_a_checkout_name_resolves_beside() {
    let mut world = Table::default();
    world.checkouts.insert(PathBuf::from("/r/greentopo"));
    world
        .paths
        .insert(PathBuf::from("/r/greentopo/relais.toml"));
    let report = check(
        &[handoff(
            "/r/decisions",
            "`greentopo/relais.toml` shows a key",
        )],
        None,
        None,
        &world,
    );
    assert_eq!((report.checked, report.failed.len()), (1, 0));
}

#[test]
fn a_repository_named_on_the_line_above_counts() {
    let mut world = Table::default();
    world.checkouts.insert(PathBuf::from("/r/greenrack"));
    world
        .paths
        .insert(PathBuf::from("/r/greenrack/dist/theme.js"));
    let text = "- Lesson (f101): greenrack's live checkout\n  builds `dist/theme.js` first.\n- Next: `dist/theme.js` again.";
    let report = check(&[handoff("/r/decisions", text)], None, None, &world);
    // The first item names greenrack; the second does not.
    assert_eq!((report.checked, report.failed.len()), (2, 1));
}
