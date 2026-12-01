+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# The lock-budget test flakes on a loaded host

## Question

`tests/review_outcomes.rs`,
`a_held_ledger_lock_makes_the_hook_journal_one_skip_within_the_budget`,
took 2.96 s against a 2500 ms budget at the pre-commit gate on a loaded
host (load about 38). It failed the 6.13.0 release commit once. Should the
budget be widened, or pinned as t05 pinned its deadline?

## Look at

- `tests/review_outcomes.rs`, the lock-budget test.
- t05's fix in the Stop deadline tests.

## Evidence

- Inbox line, 2026-11-25, from the release of 6.13.0.
- t05 (`clear-at-boundary-cap-test-flake`) fixed the same class of flake
  with `GREENBELAY_STOP_DEADLINE_MS`.

## Answer looks like

- The test passes at load 40 without changing the shipped budget.
- The shipped budget is unchanged, or a deliberate change is recorded.
