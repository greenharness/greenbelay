---
status: done
branch: prog/follow-ups/t58-bound-other-ledger-locks
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t58-bound-other-ledger-locks
plan-id: p-01M9WGEGH635SMK787J373HF0W
---
# Bound the ledger wait in plan-apply and implementation-review record

## Review panel

👉 **Decide:** none — approve if one shared bounded helper is the whole fix.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, rust, tui, unix (sonnet-5-5).
**Changed by review:** holder pid written by a guard; lock-before-write and exit 1 asserted; 5 s ceiling.
**Verdicts:** 4 approve-with-changes, backend delta approve; 6 carried or rejected; words 291 → 380 (×1.31, corrections); remove 0, merge 0.


## Picture

```
plan-review record ---\
plan-apply (2 sites) --+--> lock_ledger(store)
impl-review record ---/      30 s, budget env var
                             held: Err naming lock + holder
```

Three commands share one bounded lock helper and one failure message.

## Goal

`plan-apply` (apply and fallback) and `implementation-review record` take the
shared ledger lock with the unbounded `lock()`, so a held ledger hangs them.
Each returns within the bound, exits non-zero naming the lock and last holder,
and records nothing, as `plan-review record` does since t53 (#520).

## Non-goals

- No change to the 30 s budget, the env var, or `plan-review record`'s message.
- The hook's 2 s budget is untouched.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: no output change)

## Behaviour

- One helper `review_outcomes::lock_ledger(store)` holds t53's logic (budget,
  holder-file read, message); `plan-review record` calls it too, so the
  three commands share one message.
- `plan_apply` apply and fallback, and `implementation-review record`, call it
  in place of `lock()`; a held ledger is `Fail::Io` / `Err` with that message.
- Dry-run `plan-apply` still takes no lock.
- `lock_ledger` returns a guard that writes the holder pid once the lock is
  held and removes it on drop, so all three commands name the last holder;
  the pid may be stale and the message says so.
- Each site takes the lock before any write, so a timed-out run leaves the
  plan file and ledger untouched and "retry the same command" is safe.
- The exit code is `Fail::Io`'s 1, shared with other I/O errors.
- The `RECORD_LOCK_BUDGET` comments now say all three commands read the env var.

## Phases

- [x] Phase 1 — helper, three call sites, a test per command: `crates/greenbelay-process/src/{review_outcomes,plan_apply,impl_review_outcomes}.rs`, `tests/plan_apply.rs`, `tests/outcomes_stats.rs`.

## Verification

- A test per command holds the lock with `flock` from the test process, runs
  the command with `GREENBELAY_RECORD_LOCK_BUDGET_MS=200`, asserts exit 1
  within 5 s, the lock path and "nothing was recorded" in stderr, no
  row, the plan file bytes unchanged (plan-apply), and a fake holder pid in
  stderr; then releases and asserts success.
- `cargo test` for the three test files, `cargo clippy`.
- Revert: restore `lock()` at the plan-apply (2) and impl-review sites; the
  helper stays for `plan-review record`.

## Observed results

| Check | Input | Expected | Actual |
|---|---|---|---|
| plan-apply apply | ledger flocked, budget 200 ms | exit 1, lock path, plan bytes and rows unchanged; holder 424242 named stale; then success | pass |
| plan-apply fallback | same, `--record-fallback` | exit 1, nothing recorded; then success | pass |
| implementation-review record | same | exit 1, no row, holder named; then one row, holder file gone | pass |
| plan-review record | t53's test, through the helper | unchanged | pass |
| lint | `cargo clippy --all-targets` | no warning | 0 warnings |

## Full reviews (reference)

- backend r1: approve-with-changes (lock before write, stale-holder wording, stable prefix); r2 approve.
- lang:rust: approve-with-changes (plan file unchanged, 5 s ceiling, revert wording).
- tui: approve-with-changes; rejected a waiting line and message reflow (t53's wording unchanged).
- unix: approve-with-changes (exit 1 asserted, env-var comments).
- codex: not installed.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=d5e7f4fde804 -->
