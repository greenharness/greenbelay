---
status: approved
branch: prog/follow-ups/t63-worktree-start-sigint-leaves-worktree
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t63-worktree-start-sigint-leaves-worktree
plan-id: p-01MA1EFGVHFJ4QR840HQZN4WKA
---
# worktree start removes its half-made worktree on an interrupt

## Review panel

👉 **Decide:** none — approve if a flag-setting handler plus cleanup in `start` is the right fix, not keeping `finish --abandon`.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, rust, unix, tui (sonnet-5-5).
**Changed by review:** checks before status and pack probe; setup in its own process group; worktree and branch results reported apart.
**Verdicts:** r1 four approve-with-changes; r2 one approve, three approve-with-changes; 8 carried; words 259 → 373 (×1.44, fixes of wrong statements); remove 0, merge 0.

## Goal

An interrupt (SIGINT, SIGTERM, SIGHUP) during `greenbelay worktree start`, after `git worktree add` and before bootstrap ends, leaves a registered worktree and a branch that only `finish --abandon` clears. `start` cleans up after itself instead. Invariant: only what this `start` created is removed, never `--force` on anything older.

## Non-goals

- No cleanup for an interrupt before `git worktree add` (nothing exists) or after `start` has returned.
- No change to `finish`.

## Approach

- In `crates/greenbelay-process/src/worktree.rs`, a handler (hand-rolled `signal`, as `bounded_run.rs` already does; no new dependency) only sets an atomic flag, installed just before `git worktree add`; an inherited ignore stays ignored. SIGINT, SIGTERM and SIGHUP all exit 130 (deliberate: one code).
- `run_setup` (same file) spawns its child in its own process group, polls the flag, kills and reaps the whole group and returns. A terminal Ctrl-C still reaches it through the flag, so the stop path is the flag alone.
- `start` checks the flag after the add (a failed add with the flag set also cleans up the path and branch it created), after each bootstrap step, before the status check, before the pack probe and before the final outcome, then runs `git worktree remove --force <path>` and `git branch -D <branch>` and exits 130 (`reason: interrupted`; `worktree_removed` and `branch_removed` reported separately). The one stderr line names the path and branch removed; when git refuses the removal the worktree is kept and `finish --abandon` is named with the path quoted; a left-over branch is named as `git branch -D <branch>`.
- `--force` is safe here: the tree was created seconds ago by this process and holds only bootstrap output.

## Phases

- [ ] Phase 1 — handler, cleanup and test: `crates/greenbelay-process/src/worktree.rs`, `tests/worktree.rs`, `CHANGELOG.md`.

## Verification

Integration test in `tests/worktree.rs`: setup argv `sleep 60`, SIGINT to `start` once `bootstrap: sleep` is printed; expects exit 130, no worktree directory, no branch. A SIGTERM variant with setup `sh -c 'sleep 60 & wait'` expects no stray `sleep`; a locked worktree expects exit 130, `worktree_removed: false` and the `finish --abandon` line.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: one exit code and a stderr line)

<!-- panel: repos=greenbelay adds= reviewers=backend,language,tui,unix body-sha=ccbf75469c4b -->
