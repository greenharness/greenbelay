+++
type = "task"
mode = "afk"
status = "open"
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

