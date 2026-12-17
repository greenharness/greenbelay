---
status: done
branch: prog/follow-ups/t64-worktree-verbs-dry-run
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t64-worktree-verbs-dry-run
plan-id: p-01MA1ECCMZ5XP3CBHFJBVC37E4
---
# worktree start and finish take --dry-run

## Review panel

👉 **Decide:** none — approve if a dry run that stops short of git's own refusal is a good enough verdict.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, rust, tui, unix (sonnet-5-5).
**Changed by review:** base probe added; path mode prints one `would …` line, never a bare path; invariant narrowed to checks before the mutating git call.
**Verdicts:** r1 four approve-with-changes; r2 three approve-with-changes, one approve; 7 carried; words 490 → 707 (×1.44, fixes of unverifiable statements); remove 0, merge 0.
📄 Full reviews: [2026-12-17-worktree-verbs-dry-run.reviews.md](2026-12-17-worktree-verbs-dry-run.reviews.md)

## Goal

`greenbelay worktree start` and `finish` each take `--dry-run`: they run every read-only check the real verb runs and print the verdict, and change no worktree, local branch or file (the fetch may update remote-tracking refs). Invariant: the verdict a dry run gives is the verdict the real call would reach at every check before its mutating git call (`worktree add`, `worktree remove`), and the real path is untouched. Git's own refusal at that call, and the stops after `worktree add` (bootstrap, dirty tree, pack behind), are not predicted; USAGE says so.

## Non-goals

- No dry run of the bootstrap steps: they run project commands and need the worktree to exist. `start --dry-run` reports whether bootstrap would run, not its result, and does not probe the pack.
- No new exit code, no change to the real verbs' output.

## Code review

- greenbelay: backend, lang:rust, unix, tui

## Behaviour

- `--dry-run` is a boolean flag on both verbs (a value on it is a usage error, as for the other booleans; repeating it is accepted; no flag of either verb is meaningless with it). USAGE and the module doc name it.
- `start --dry-run`: runs the name checks, the fetch, the board read, the overlap check, the branch-name and branch-exists checks and the path-exists check. It also verifies the base with `git rev-parse --verify -q <base>^{commit}` (exit 2, `worktree add refused`). It never runs `git worktree add`, bootstrap or the status probe. Every stop the real verb makes before `git worktree add` keeps its exit code and reason. When all pass: exit 0, status `dry-run`, reason `would start`, facts `path`, `branch`, `base`, `bootstrap` (`would run`, or `skipped` under `--no-bootstrap`; the steps are not read), `board`. In path mode stdout carries one line `would start <path>` (never a bare path: nothing exists to `cd` into); with `--json` it carries the JSON document; stderr does not repeat it.
- `finish --dry-run`: runs every probe up to the removal, including `--abandon`'s unpushed check. It never runs `git worktree remove` or `update-ref -d`; git refusing the removal (a locked worktree) is not predicted. A stop keeps its code and `kept` facts. When nothing stops: exit 0, status `dry-run`, reason `would remove`, facts the same as a real run minus `branch_kept`, plus `would_delete_branch` (always true: the tip-guarded delete is attempted). In path mode stdout carries one line `would remove <path>`, never a bare path.
- The fetch still runs (it moves remote-tracking refs, never a worktree, branch or file): a verdict on stale refs would not be the real one. USAGE says so.

## Phases

- [x] Phase 1 — the flag on both verbs (an `Outcome::dry` constructor with status `dry-run` in place of `stop`'s done/stopped choice, `path` left `None`) with a no-change test each: `crates/greenbelay-process/src/worktree.rs`, `tests/worktree.rs`, a changelog note.

## Verification

- `start --dry-run` on a clean repo: exit 0, JSON `status` `dry-run`; the `app-wt-<slug>` directory, the branch and the `git worktree list` output are unchanged. The same call then without the flag creates it.
- `start --dry-run` on an existing branch, an existing path, and an overlap: the real verb's exit code and reason, nothing created.
- `finish --dry-run` on merged work: exit 0 `would remove`, the worktree directory, its branch and the worktree list unchanged; on unmerged work: exit 1 `kept`; with `--abandon` and unpushed commits: exit 2.
- A snapshot of `git worktree list`, the branch list and the directory listing is equal before and after each dry run.
- Each dry-run test asserts status `dry-run` and the reason, then runs the real verb and sees it succeed; snapshots include `git for-each-ref refs/heads`.
- `start --dry-run --no-bootstrap`: `bootstrap` is `skipped`. A bad `--base`: exit 2. `--dry-run=x`: exit 2, nothing created. Origin unreachable: exit 3, as the real verb.
- `finish --dry-run` on a worktree a session owns: exit 1 `kept` with `owner`, nothing removed.
- In path mode both verbs print the one `would …` line on stdout; `--json` prints the document.
- The changelog names the `dry-run` status and the `would_delete_branch` fact.
- `cargo test` and the repository's gates pass.

## Observed results

- `start --dry-run` (clean repo): exit 0, status `dry-run`, reason `would start`, `bootstrap` `would run`; path mode prints `would start <path>`; worktree list, `refs/heads` and the parent directory unchanged; the same call without the flag then creates the worktree (`start_dry_run_reports_the_verdict_and_creates_nothing`).
- Stops: existing branch exit 2 `branch exists`, existing path exit 2 `path exists`, overlap exit 1 `overlap`, bad `--base` exit 2 `worktree add refused`, unreachable origin exit 3; snapshot unchanged each time (`start_dry_run_stops_where_the_real_verb_stops`, `dry_run_flag_edges`).
- `--no-bootstrap`: `bootstrap` `skipped`; repeated `--dry-run` accepted; `--dry-run=x` exit 2, nothing created.
- `finish --dry-run`: unmerged exit 1 `kept`; merged exit 0 `would remove` with `would_delete_branch` true, path mode `would remove <path>`, tree and branch still there, then the real call removes it; `--abandon` with unpushed commits exit 2, pushed work exit 0 `would remove`; a session-owned tree exit 1 `kept` with `owner`, with and without `--abandon`.
- `cargo test --test worktree` green; the commit gates (clippy, 27 checks) pass.

## Decision log

- Picture: skipped. One flag on two verbs has no flow worth drawing.
- Departure: `Outcome::dry` carries the `would …` line in `path` (the field printed on exit 0 in path mode), not `None`; the plan text said otherwise.
- Not built, deliberate: a `-n` short flag (the verbs have no short flags), a locked-worktree probe, a `dry-run:` stderr prefix.

## Implementation review

- implementation-review (opus): round 1 approve-with-changes (2 blocking on plan closure, 1 high owner test), fixed in 92bc53ec and this closing commit; Delta approve-with-changes, its two blocking findings were this plan's closure, committed here.
- code-review backend, lang:rust, unix, tui: round 1 approve-with-changes, low findings fixed (tests, USAGE wording); `deliberate: Outcome::dry mirrors Outcome::stop, a rename is a follow-up`, `deliberate: no short flags on these verbs`.
<!-- panel: repos=greenbelay adds= reviewers=backend,language,tui,unix body-sha=a247ee47461b -->
