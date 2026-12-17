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

- [x] Phase 1 — handler, cleanup and the three tests above: `crates/greenbelay-process/src/worktree.rs`, `tests/worktree.rs`, `CHANGELOG.md`.

## Verification

Integration test in `tests/worktree.rs`: setup argv `sleep 60`, SIGINT to `start` once `bootstrap: sleep` is printed; expects exit 130, no worktree directory, no branch. A SIGTERM variant with setup `sh -c 'sleep 61.17 & wait'` expects no stray `sleep`; a locked worktree expects exit 130, `worktree_removed: false` and the `finish --abandon` line.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: one exit code and a stderr line)

## Observed results

Tests `an_interrupt_during_bootstrap_removes_the_half_made_worktree`, `a_sigterm_kills_the_setup_group_before_the_tree_goes`, `a_refused_removal_keeps_the_tree_and_names_the_recovery`. SIGINT during `sleep 60` setup: exit 130, JSON `worktree_removed` and `branch_removed` true, no directory, no branch. SIGTERM with `sh -c 'sleep 61.17 & wait'`: exit 130, no tree, `pgrep -f 'sleep 61.17'` empty. Locked worktree: exit 130, `worktree_removed` and `branch_removed` false, stderr names `finish '<path>' --abandon`.

## Implementation review

Round 1 (four reviewers) accepted: drop the repo-wide `worktree prune`; remove only a registered worktree; delete the branch only while it still sits on the base; ignore the signals during cleanup; exit 130 in the usage text. Round 2 accepted: cleanup git calls bounded to 10 s with an immediate stderr line; tests wait for a marker the setup touches, not a fixed sleep (which exposed a real race: a process forked while the group kill walked escaped it, so the group is killed again after the leader is reaped). Round 3 accepted: the cleanup keeps the handler armed, runs its git calls in their own process group and skips the steps left on a second signal (no `SIG_IGN` shield); the group sweep runs before `wait`; the CHANGELOG entry is `minor`. Round 4 accepted: `Group` enum instead of a bool; the removal step may take 120 s (10 s for the others); the sweep comment placed above its call. Carried: setup now runs in a background process group, so a step reading `/dev/tty` stops (stdin is null; accepted); the second-signal skip has no test; the pack probe (20 s) and a signal after the last check are not interruptible.

<!-- panel: repos=greenbelay adds= reviewers=backend,language,tui,unix body-sha=ccbf75469c4b -->
