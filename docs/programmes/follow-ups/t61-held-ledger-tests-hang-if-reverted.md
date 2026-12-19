+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Make the held-ledger tests fail, not hang, if the bound is reverted

## Question

The three held-ledger tests from #528 (`plan-apply` apply, `plan-apply`
fallback, `implementation-review record`) hold the ledger from a second lock
and assert a bounded exit. If the 30 s bound is reverted, each blocks on the
lock forever instead of failing. Should each test carry its own deadline, so a
reverted bound fails the test within a fixed time?

## Look at

- PR #528 (merge c7af7250): the three tests and the shared `lock_ledger` helper.
- The reviewer note on #528: the held-lock tests would hang rather than fail
  if the bound were reverted. Carried, not fixed.

## Answer looks like

- Reverting the bound makes each of the three tests fail within a fixed time,
  naming the lock path, and all three still pass on main.

## Resolution

gist: each held run now waits through `held_run::wait_within` with a 10 s deadline; a reverted bound fails the test naming the lock, and the run's process group is killed.

- The helper (`tests/held_run/mod.rs`) drains stdout and stderr on
  threads and polls `try_wait`. When the deadline passes, it kills and reaps the child's
  process group and panics with `held run still blocked after <n> s`, the
  lock path, the pid and `next: check lock_ledger still bounds its wait`. A
  pipe that a descendant still holds after a normal exit fails with its own
  message. The helper has its own module, not `common`, because the workspace
  denies `#[allow]`.
- Reverted to a blocking `lock()`, the three tests fail in 10.2 to 10.4 s
  each. Blocking only when a holder file exists reaches the two stale-holder
  runs, which fail in 10.4 to 10.8 s. No killed pid is left. All tests pass on
  main's code.
- Self-tests: `tests/held_run_deadline.rs`.
- Out of scope, caller-local: the held-lock tests in `tests/review_outcomes.rs` and `tests/plan_review.rs` still wait with `.output()` and no deadline, so a reverted bound would hang them too; this ticket covers the five held runs named above (three test functions, the apply test holding two). Filed as a follow-up in the fold.
- Plan: `docs/plans/2026-12-16-held-ledger-tests-deadline.md`.
