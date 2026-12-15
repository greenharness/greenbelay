+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Bound the ledger wait in `plan_apply` and `implementation-review record`

## Question

t53 made `plan-review record` take the ledger lock with `lock_within` (30 s,
shortened by `GREENBELAY_RECORD_LOCK_BUDGET_MS`) and exit 1 naming the holder.
`plan_apply` and `implementation-review record` still take the same lock with
`lock()` and wait forever, so a contended ledger hangs them the same way. Should
each use `lock_within` with the same budget and the same named failure?

## Look at

- t53's Resolution and its PR (#520): `lock_within`, the budget env var, the
  `outcomes.jsonl.lock.holder` file.
- The `plan_apply` and `implementation-review record` call sites of `lock()`.

## Answer looks like

- Both commands return within the bound when the ledger is held, exiting
  non-zero with the lock and last holder named and nothing recorded.
- A test per command that holds the ledger from a second process and asserts
  the bounded exit, then success after release.

## Resolution

gist: `plan-apply` (apply and fallback) and `implementation-review record` take the ledger lock through one shared `lock_ledger`, within 30 s (shortened by `GREENBELAY_RECORD_LOCK_BUDGET_MS`), and fail naming the lock and last holder with nothing recorded; `plan-review record` uses the same helper. A test per command holds the ledger with `flock`, asserts the bounded non-zero exit, then success after release. Answer to the question: yes, same budget and same message.
