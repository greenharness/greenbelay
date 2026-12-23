+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Bound the remaining held-lock tests

## Question

The held-lock tests in `tests/review_outcomes.rs` and `tests/plan_review.rs` still
wait with no deadline, so a reverted lock bound would hang them instead of failing.
Should they use the `held_run` deadline of `tests/held_run`?

## Look at

- `tests/review_outcomes.rs`: `a_held_ledger_lock_makes_the_hook_journal_one_skip_within_the_budget`,
  `record_on_a_held_ledger_exits_within_the_budget_naming_the_lock`.
- `tests/plan_review.rs`: the tests that call `hold_ledger_lock`.
- `tests/held_run/mod.rs` and `tests/held_run_deadline.rs`.
- `t61-held-ledger-tests-hang-if-reverted.md`, which left these out of scope.

## Answer looks like

- Each of those held runs waits through `held_run::wait_within`; reverting the
  bound fails the test naming the lock within a fixed time.

## Done when

The tests pass on main's code and fail, without hanging, with the bound reverted.
