---
status: active
branch: prog/follow-ups/t61-held-ledger-tests-hang-if-reverted
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t61-held-ledger-tests-hang-if-reverted
plan-id: p-01M9ZMDD8JXQ7J9XF0SCFDR7YA
---
# Give the held-ledger tests their own deadline

## Review panel

👉 **Decide:** none — approve if a 10 s per-run deadline turns a reverted lock bound into a failure.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5), codex.
**Changed by review:** self-test in its own `tests/wait_within.rs`; bounded drains on every path; item-level dead_code allows.
**Verdicts:** 4 approve-with-changes, 1 approve (round 2); 9 carried; words 433 → 574 (×1.33); remove 0, merge 0.
📄 Full reviews: [2026-12-16-held-ledger-tests-deadline.reviews.md](2026-12-16-held-ledger-tests-deadline.reviews.md)

## Picture

```
test holds outcomes.jsonl.lock (flock)
   |
   spawn greenbelay ... --> common::wait_within(child, 10 s, lock)
                             |-- exits in time: Output, asserts as today
                             `-- still running: kill, panic naming lock
```

A held run either exits within the deadline or is killed and fails the test.

## Goal

The three held-ledger tests from #528 (`plan-apply` apply, `plan-apply`
fallback, `implementation-review record`) wait on the child with
`wait_with_output`. If the 30 s bound were reverted to the blocking `lock()`,
each would block forever instead of failing. Each held run gets a deadline:
past it, the child is killed and the test fails naming the lock path.

## Non-goals

- No production change: the bound, its budget env var and its message stay.
- The runs after the lock is released keep their plain wait.

## Code review

- greenbelay: backend, lang:rust (unix, tui left out: test-only, no output change)

## Behaviour

- `tests/common/mod.rs` gains `wait_within(child: Child, deadline: Duration, lock: &Path) -> Output`.
  The helper takes and drops the child's stdin itself, after the caller has written. stdout and stderr drain on
  threads; `try_wait` polls every 20 ms. Past the deadline, or on a
  `try_wait` error, it kills and reaps the child, gives the drain
  threads a bounded join of 500 ms and abandons unfinished ones (a grandchild
  holding a pipe cannot hang it; the panic then says `stderr unavailable`), then panics:
  `held run still blocked after <n.1> s`, `lock: <lock.display()>`,
  `next: check lock_ledger still bounds its wait`, then the captured stderr.
  A normal exit is bounded too: the drains get the rest of the deadline (at
  least 500 ms), and a drain still open then (a descendant holding the pipe)
  fails the test the same way, never an unbounded join.
- `wait_within` and `write_fake` each get `#[allow(dead_code)]` (not a module-wide allow): each test binary that includes `common` uses only some of its helpers, and `plan_apply.rs` and `outcomes_stats.rs` use no `write_fake`.
- A committed self-test in a new `tests/wait_within.rs` (with `mod common;`, so it runs once, not in every binary) runs a `sleep 60` child with a 1 s deadline and
  expects the panic (`#[should_panic(expected = "held run still blocked")]`).
- The five held runs (two in the apply test, two in the impl-review test,
  one in the fallback test) call it with a 10 s deadline, a hang guard above
  the 5 s elapsed asserts, which stay.
- `tests/plan_apply.rs` and `tests/outcomes_stats.rs` add `mod common;`.

## Phases

- [x] Phase 1 — helper and the three tests: `tests/common/mod.rs`,
  `tests/wait_within.rs`, `tests/plan_apply.rs`, `tests/outcomes_stats.rs`.

## Verification

- The three tests pass on this branch (`cargo test --test plan_apply held`,
  `cargo test --test outcomes_stats held`).
- Revert check, not committed: in `lock_ledger`, replace the bounded wait with
  a blocking `flock(LOCK_EX)`; the three tests fail within about 10 s each,
  the panic naming `outcomes.jsonl.lock`, and a `pgrep -f` scoped to this run's temp dir
  (not other sessions' greenbelay processes) finds no leftover child (a leftover process fails the verification); the measured wall times go in the PR body.
  Restore and rerun green.
- `cargo test --test wait_within`: the `sleep 60` child with a 1 s deadline panics with `held run still blocked` in about 1 s, and `pgrep -x sleep` shows no leftover.
- `cargo clippy --all-targets` with no warning.

## Decision log

- Deviation from Behaviour: the helper lives in `tests/held_run/mod.rs`, not
  `tests/common/mod.rs`. The workspace denies `#[allow]`
  (`allow_attributes`, `Cargo.toml`), and `#[expect(dead_code)]` fails in a
  binary that does use the helper. A module that only its three users include
  needs no suppression. `common` is unchanged.
- The self-tests are `tests/held_run_deadline.rs`. A binary named `held_run`
  would clash with the module directory.
- Carried review findings, done: the child runs in its own process group and
  both failure paths kill the group. A pipe held after exit has its own panic
  text, which does not mention `lock_ledger`, and its own self-test. Leftover
  checks use the recorded pids and unique `sleep 60.041x` markers, never a
  name `pgrep`. The drains wait until `max(deadline_end, now + 500 ms)`.

## Outcome

| Check | Expected | Actual |
|---|---|---|
| `cargo test --test held_run_deadline --test plan_apply --test outcomes_stats` | pass | 3 + 42 + 15 passed |
| Revert A: `lock_ledger` takes a blocking `lock()` | the 3 tests fail at about 10 s and name the lock | record 10.36 s, apply and fallback 10.15 s; each panic names `outcomes.jsonl.lock` |
| Revert B: blocking only when the holder file exists (Codex #2) | the 2 stale-holder runs fail | record 10.81 s, apply 10.36 s; fallback passes (no holder) |
| Killed pids after A and B (`kill -0`) | gone | all 7 gone |
| Self-tests | the deadline, held-pipe and normal paths | all 3 pass in 1.1 s; the descendant pid is gone |
| `cargo clippy --all-targets -- -D warnings` | clean | clean |

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix,codex body-sha=674796493e8e -->
