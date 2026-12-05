+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: pinned, not widened: `GREENBELAY_HOOK_LOCK_BUDGET_MS` lets the test wait 200 ms; the shipped budget stays 2 s.

Pinned, as t05 pinned the Stop deadline. Widening the 2500 ms ceiling only
moves the load at which it fails: the test timed the whole hook process
against the 2 s lock wait plus 0.5 s of slack, and process start at load 38
ate it. The hook now reads its lock budget through `hook_lock_budget()`:
`HOOK_LOCK_BUDGET` (2 s), or `GREENBELAY_HOOK_LOCK_BUDGET_MS` in whole
milliseconds (unparsable keeps 2 s, silently; a larger value is clamped
to 2 s, so the override only shortens the wait). The test pins 200 ms on its
own hook call and asserts at least 200 ms and under 2 s, so an ignored
override fails it deterministically; the harness's `bin()` removes the
variable for every other test. A unit test holds the parsing.

Measured with 25 busy loops added (1-minute load 120 to 146, 5-minute 42 to
50): the test passed 5 of 5, `took` 220 to 226 ms. The real hook on a held
lock with no override took 2052 ms and with `abc` 2027 ms, one `skipped`
each: the shipped budget is unchanged. Plan:
`docs/plans/2026-12-05-pin-the-hook-lock-budget.md`.
