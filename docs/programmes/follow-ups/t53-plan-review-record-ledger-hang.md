+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# plan-review record hangs on a contended ledger

## Question

`greenbelay plan-review record` hung on the ledger while other sessions
were writing to it, and the session killed it. The review findings were
not recorded. Should the command wait on the ledger with a bound, and fail
with a named cause rather than block, so a review's rows are written or the
failure is visible?

## Look at

- The `plan-review record` code in `crates/` and the ledger lock it takes.
- The contention: other sessions were live on the repository when it hung
  (skills t10's implementation review, filed from its final answer).

## Answer looks like

- A run that finds the ledger held returns within a bound, exiting non-zero
  with the holder named, or writes its rows once the lock frees.
- A test that holds the ledger from a second process and asserts the bounded
  exit.

## Resolution

gist: `plan-review record` takes the ledger lock within 30 s (shortened by `GREENBELAY_RECORD_LOCK_BUDGET_MS`) and exits 1 naming the lock, the last recorded holder pid and that nothing was recorded.

Yes, wait with a bound. `record` now uses `lock_within`; on timeout it names the lock path and the last recorded holder (`outcomes.jsonl.lock.holder`, written by `record` under the lock and removed before release; the hook and `plan_apply` write none, so it can read `no holder recorded` or a stale pid, and the message says so). No row is written on a timeout; the caller re-runs the command. A test holds the ledger with a second flock and asserts exit 1 inside 2 s, then success after release. `plan_apply` and `implementation-review record` keep their unbounded waits (not filed as a ticket here: same one-line change in each).

