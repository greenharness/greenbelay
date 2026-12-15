---
status: done
branch: prog/follow-ups/t58-bound-other-ledger-locks
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t58-bound-other-ledger-locks
---
# Bound the ledger wait in plan-apply and implementation-review record

## Picture

```
plan-review record ---\
plan-apply (2 sites) --+--> review_outcomes::lock_ledger(store)
impl-review record ---/       lock_within(30 s, GREENBELAY_RECORD_LOCK_BUDGET_MS)
                              held -> Err "ledger lock <path> still held after N ms
                                           (<holder>); nothing was recorded; retry"
```

## Goal

`plan-apply` (apply and fallback) and `implementation-review record` take the
shared ledger lock with the unbounded `lock()`, so a held ledger hangs them.
Each returns within the bound, exits non-zero naming the lock and last holder,
and records nothing, as `plan-review record` does since t53 (#520).

## Non-goals

- No change to the 30 s budget, the env var, or `plan-review record`'s message.
- The hook's 2 s budget is untouched.

## Code review

- greenbelay: backend, lang:rust

## Behaviour

- One helper `review_outcomes::lock_ledger(store)` holds t53's logic (budget,
  holder-file read, message); `plan-review record` calls it too, so the
  three commands share one message.
- `plan_apply` apply and fallback, and `implementation-review record`, call it
  in place of `lock()`; a held ledger is `Fail::Io` / `Err` with that message.
- Dry-run `plan-apply` still takes no lock.
- The holder file is still written only by `plan-review record`; the other
  lockers name it as "last recorded holder, may be stale".

## Phases

- [x] Phase 1 — helper, three call sites, a test per command: `crates/greenbelay-process/src/{review_outcomes,plan_apply,impl_review_outcomes}.rs`, `tests/plan_apply.rs`, `tests/outcomes_stats.rs`.

## Verification

- A test per command holds the lock with `flock` from the test process, runs
  the command with `GREENBELAY_RECORD_LOCK_BUDGET_MS=200`, asserts exit
  non-zero within 2 s, the lock path and "nothing was recorded" in stderr, no
  row; then releases and asserts success.
- `cargo test` for the three test files, `cargo clippy`.
- Revert: restore `lock()` at the three sites.
