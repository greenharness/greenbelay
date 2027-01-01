---
status: open
branch: prog/follow-ups/pearly-rain-greenbelay-worktree-tests-red-in-a-background-ru
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/pearly-rain-greenbelay-worktree-tests-red-in-a-background-ru
---
# Worktree tests survive a background run

## Goal

Four `tests/worktree.rs` tests were red in a full run started in the
background (f565). Cause, reproduced: a shell that starts a job with `&`
(a non-interactive shell, no job control) passes it SIGINT as *ignored*, and every child inherits that. The
binary keeps an inherited-ignored signal ignored on purpose
(`interrupt::install`, `install_interrupt_handler`), so the tests that send
`kill -INT` to the spawned binary see it carry on: exit 0 or a 60 s fetch
timeout instead of 130 / death by SIGINT. Reproduced with `cargo test --test
worktree &` (4 red: `an_interrupt_during_bootstrap_removes_the_half_made_worktree`,
`a_refused_removal_keeps_the_tree_and_names_the_recovery`,
`a_sigint_during_start_fetch_…`, `a_sigint_during_finish_fetch_…`); the same
run in the foreground, under heavy CPU load, and the full suite through the
Bash tool's background all pass. Not load, not a replaced binary. The SIGTERM
test is green because only SIGINT is inherited ignored.

## Phase 1 — restore SIGINT's default in the spawned binary

In `tests/worktree.rs`, the two spawns that then send `-INT`
(`interrupted_start`, `interrupted_fetch`) reset SIGINT to `SIG_DFL` in the child
with `CommandExt::pre_exec` (async-signal-safe `signal(2)`, declared as the file
already declares `kill`). The binary is unchanged: keeping an inherited-ignored
signal ignored is its contract.

Verify: `cargo test --test worktree` in the foreground, and again as
`sh -c 'cargo test --test worktree &'`-style background job, all green.

Verified (2027-01-01): before the fix, `sh -c 'cargo test --test worktree &
wait'` → `test result: FAILED. 34 passed; 4 failed` (the four named above). After:
the same background form → `test result: ok. 38 passed; 0 failed`; the
foreground run → `test result: ok. 38 passed`.

## Code review

lang:rust, unix
