+++
type = "task"
mode = "afk"
status = "open"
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

## Handoff

held: PR #534 has every CI check green but is not merged. greensummit/push-gate never posts in greenbelay (no poster job; t62, PR #532 open) and no decision allows an rnd merge on the checks alone. Needs the person's call on the rnd merge rule, then merge #534 with a merge commit. Branch prog/follow-ups/t61-held-ledger-tests-hang-if-reverted holds the work and the plan Outcome; do not relaunch until then.
