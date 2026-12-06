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

gist: `amont_stub` now writes its stubs through `common::write_fake`, which primes the stub and retries ETXTBSY; a rename cannot help, because the forked child keeps the inode open until it execs.

Write-then-rename leaves the same inode open in a sibling's forked child, so it stays busy. `tests/common`'s `write_fake` already retried the priming exec on errno 26 (up to 10 s) for five other test files; `amont_stub` kept its own unretried copy, which the flake hit. It now calls `write_fake`. No production change, no new helper. The other stub writers in `tests/hook.rs` are untouched. Plan: `docs/plans/2026-12-05-hook-stub-etxtbsy.md`.

Not a reproduction: the evidence is that `write_fake` is the mechanism five other test files already rely on, plus 20 passing runs at 16 threads on macOS (where the race was never seen). Ubuntu CI is the Linux check. The stubs now carry `write_fake`'s `FAKE_PRIME` guard line; the hook never sets it.

Follow-up for the driver: `tests/hook.rs` still has other stub writers that write, chmod and exec with no retry (some prime with `let _ =`); the same race can reach them. Deliberately left out here: one ticket, one priming exec.
