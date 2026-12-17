---
status: active
branch: feat/worktree-verbs
repos: [greenbelay]
adrs: []
ticket: decisions:mechanical-verbs/t03-worktree-verbs
plan-id: p-01MA0ZF0F91PQHY01QK328SWAZ
---
# `greenbelay worktree start|finish`

## Review panel

👉 **Decide:** none — approve if `greenbelay worktree start|finish` over the board's merged verdict is the whole verb pair.
📍 greenbelay · 1 phase · 1 release · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5).
**Changed by review:** exit codes and streams pinned; finish fetches and deletes squash-merged branches by guarded update-ref; Verification section added.
**Verdicts:** 4 approve-with-changes; backend re-run approve-with-changes; 9 carried (fetch timeout, JSON key test, bootstrap-failure next command, contract note); words 270 → 719 (×2.7, high fixes); remove 0, merge 0.

## Goal

- G2: worktree start and finish verbs replace hand worktree setup and teardown.
- Invariant: finish never removes a worktree with unmerged or unpushed work, and never uses `--force`.

Owner, flags and exit codes are decided by t02 (mechanical-verbs): `greenbelay worktree start <repo> <slug> --branch B [--base origin/main] [--ticket K] [--no-bootstrap] [--json]` and `finish <path> [--abandon] [--json]`. Exit 0 done, 1 stopped on a judgement (JSON names it), 2 refused, 3 board or fetch unavailable.

## Picture

```
start: fetch (fail: exit 3)
  -> board --json
  -> overlap? print it, exit 1; existing branch? exit 2
  -> worktree add --no-track (git's ref lock settles a race)
  -> bootstrap (fail: keep worktree, exit 1), clean-tree check
  -> JSON of facts

finish: fetch (fail: exit 3)
  -> board entry for path
  -> merged, clean, unowned? no: print why, exit 1
     (--abandon: clean, every commit on a remote ref, else exit 2)
  -> worktree remove (no --force)
  -> update-ref -d guarded on the seen tip, else branch_kept
```

Start stops on an overlap before it creates anything; finish removes only
what the board reads as merged.

## Phases

- [x] Phase 1: `crates/greenbelay-process/src/worktree.rs` (new, registered in `crates/greenbelay-process/src/lib.rs`), `src/main.rs` (dispatch, usage), `tests/worktree.rs`, `CHANGELOG.md`, then a release.
  - start: overlap is another board entry with the same branch, or with `--ticket`; it exits 1 and prints it as the open decision before creating anything. An existing branch is refused (exit 2). Two concurrent starts of one branch are settled by git's own ref lock: one creates, the other exits 2. Bootstrap precedence: `--no-bootstrap`, then the `relais.toml` setup argv (spawned without a shell, stdin `/dev/null`), then a lockfile table flagged `detected`. A bootstrap failure keeps the worktree, exits 1 and names its path and the failing argv in the JSON. The tree is checked clean after bootstrap and the pack probed.
  - finish: fetches first (exit 3 if fetch or board is unavailable; no stale read). It removes only when the board reads the branch merged against `origin/<default>`, the tree is clean with nothing untracked, and no live owner holds it; otherwise exit 1 with the reason and, for work worth abandoning, the `--abandon` command. `--abandon` needs a clean tree and every commit reachable from a remote ref, checked after the fetch with `git rev-list <branch> --not --remotes` (output empty means reachable; otherwise exit 2 naming the commits). Never `--force`; git's own refusal of a locked or dirty tree is the last guard. The branch is deleted by `git update-ref -d` guarded on the tip the board saw (`branch -d` refuses a squash-merged branch); otherwise it is kept and the JSON says `branch_kept`. Safe to rerun.
  - streams and exit codes: stdout holds the bare path on exit 0 (empty on exit 1 to 3), or the JSON document under `--json` on every exit; every message and bootstrap output goes to stderr, plain text with no colour, one line per start step (`fetching origin`, `checking board`, `bootstrap: <argv>`); every refusal says what happened, why and the next command; stdout is written with `writeln!` and a `BrokenPipe` is a quiet exit; neither verb prompts. Exit 1: overlap, bootstrap failure, unmerged, dirty or owned work. Exit 2: bad flags, unknown path, existing branch, `--abandon` with unpushed commits. Exit 3: fetch or board unavailable.

## Verification

Tests in `tests/worktree.rs` use real git repos with a bare local origin, as `tests/board.rs` does.

- Overlap on the board stops start: exit 1, JSON names it, no directory created.
- Unmerged work is kept; merged work and a squash-merged branch are removed with the branch deleted.
- A local-only merge, a dirty tree, an untracked file, a live owner and a locked worktree are each kept.
- `--abandon` removes a clean pushed tree and refuses unpushed commits.
- An existing branch exits 2 with nothing created; two concurrent starts of one branch give one success and one refusal; a second finish on the removed path exits 2 (unknown path) and changes nothing.
- stdout carries only the path or the JSON, messages go to stderr.
- Also covered: a modified tracked file, a worktree a session owns (with and without `--abandon`), a locked worktree and a slug that escapes the parent directory are each kept or refused.
- An unreachable origin exits 3; a failing setup argv exits 1 and keeps the worktree.

## Non-goals

- Porting `sweep.py`; pack refresh writes; branch naming.

## Code review
- greenbelay: backend, lang:rust, unix

## Full reviews (reference)

Round 1: backend, lang:rust, tui, unix, each approve-with-changes. Round 2: all four, then backend on the final body, approve-with-changes. Carried into implementation: bounded fetch, JSON key-set test, `--abandon` hint after a bootstrap failure, bootstrap precedence test, pack probe notes, `cli` code-review profile omitted (an added subcommand of an existing CLI).

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=883255267f3f -->
