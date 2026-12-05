+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# The hook stub test flakes on ETXTBSY

## Question

`tests/hook.rs`, `a_gate_with_now_is_offered_it`, failed once on
`tests (ubuntu-latest)` with `Text file busy` (ETXTBSY) when it executed the
amont stub it had just written (`tests/hook.rs:191`). A sibling test that
forks while the stub's write handle is open keeps the file busy. A re-run
passed. Should the stub be written so that no fork can inherit its handle?

## Look at

- `tests/hook.rs`, `amont_stub`: it writes the script, sets the mode, then
  runs it once to prime it.

## Evidence

- Inbox line, 2026-12-01: PR #369, CI run 46604252183, the only failure.

## Answer looks like

- The stub is written to a temporary name, closed, then renamed into place
  (or the first exec retries on ETXTBSY), and the test passes under
  `cargo test` with many threads on Linux.

## Resolution

gist: the stub's priming exec retries on ETXTBSY; a rename cannot help, because the forked child keeps the inode open until it execs.

Write-then-rename leaves the same inode open in a sibling's forked child, so it stays busy. `run_stub_retrying_etxtbsy` in `tests/hook.rs` retries the priming exec on errno 26, yielding (no sleep, per tests.no-real-waits), until a 10 s deadline, then panics naming the stub, attempts and elapsed time. A closure-seam test (`a_busy_stub_is_retried_and_other_errors_are_not`) holds the retry deterministically. Each test has its own stub directory (`home()` is per test thread) and the later execs run after the priming one returned, so they see a closed handle. No production change. Plan: `docs/plans/2026-12-05-hook-stub-etxtbsy.md`.
