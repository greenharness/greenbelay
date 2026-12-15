---
status: done
branch: prog/follow-ups/t53-plan-review-record-ledger-hang
repos: [greenbelay]
ticket: greenbelay:follow-ups/t53-plan-review-record-ledger-hang
plan-id: p-01M9VKV8FCCWADM52BEFQG7YPW
---
# Bound the plan-review record ledger wait

## Review panel

👉 **Decide:** none — approve if a bounded wait with a named failure is the whole fix.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: architect, backend, lang:rust, po, tui, unix (sonnet-5-5).
**Changed by review:** holder file removed on release and worded as last recorded; budget unit test; unix-only and stdout-empty noted.
**Verdicts:** round 2: 1 approve, 5 approve-with-changes (medium/low only); 9 carried into implementation (holder-pid tests, cfg(unix), message wording, budget warning); words 292 → 403 (×1.38, edits fix review findings); remove 0, merge 0.

## Picture

```
plan-review record
  prepare_store
  lock_within(outcomes.jsonl.lock, <= 30 s)   was: lock() waits forever
    got it  -> write holder pid -> record_locked -> rows
    timeout -> exit 1: "ledger lock <path> is held by ...; nothing was recorded"
```

The picture shows the one changed step: the wait on the ledger lock now ends.

## Goal

`greenbelay plan-review record` takes the ledger lock with `lock()`, which
waits for as long as another holder keeps it. With other sessions writing,
it hung and the session killed it, so the review rows were lost silently.
Make the wait bounded: the command takes the lock within a budget, or exits
non-zero naming the lock and its holder.

## Phases

### Phase 1 — bounded wait in `crates/greenbelay-process/src/review_outcomes.rs` and `tests/review_outcomes.rs`

- `record` in `crates/greenbelay-process/src/review_outcomes.rs` (tested in `tests/review_outcomes.rs`) takes
  `lock_within` with a 30 s budget, overridable shorter by
  `GREENBELAY_RECORD_LOCK_BUDGET_MS` (a larger value is clamped, as the
  hook's budget is).
- After taking the lock it writes its pid to `outcomes.jsonl.lock.holder`
  (best effort) and removes the file before releasing the lock. The hook and
  other lockers write none, so on timeout the error names the lock path and
  the pid as the last recorded holder when the file holds one, says nothing
  was recorded and to retry; exit 1, the code of the other record failures.
  An unparsable budget variable keeps 30 s, as the hook's does. Off unix
  `lock_within` takes no lock, so the bound and its test are unix-only.
- `plan_apply` and `implementation-review record` keep their own waits (not
  this ticket).

## Non-goals

- `plan_apply` and `implementation-review record` waits stay as they are.
- No change to the hook's 2 s budget.
- No spill file for the rows on timeout and no progress line while waiting:
  the gain is a visible failure, and the caller re-runs `record`.

## Verification

- A test holds the ledger from a second process (flock on the lock file),
  runs `plan-review record` with the budget pinned to 200 ms, asserts exit 1
  within 2 s, a stderr naming the lock, an empty stdout, and no row written; after release
  the same command exits 0.
- A unit test of `record_lock_budget`: unset, larger than 30 s (clamped),
  non-numeric. The holder file is gone after a clean record.
- `cargo test -p greenbelay --test review_outcomes` and the unit tests.

## Code review
- greenbelay: backend, lang:rust

## Verification record

Observed before the push:

- Held ledger, budget 200 ms: exit 1, stdout empty, stderr names `outcomes.jsonl.lock`, `nothing was recorded` and `no holder recorded`, no row written, under 2 s (`record_on_a_held_ledger_exits_within_the_budget_naming_the_lock`, ok).
- Seeded holder file `424242`: stderr names that pid; after release, `record` exits 0, rows are written, the holder file is gone (same test).
- `parse_record_lock_budget` unset, 100, 999999, abc: 30 s, 100 ms, 30 s, 30 s (unit test, ok).
- `cargo test --test review_outcomes`: ok.

## Implementation review

- implementation-review (opus): approve-with-changes; same-line reasons on two discards and the 2 s test bound fixed; panic leaving a stale holder file is `deliberate: the message labels the pid possibly stale`.
- code-review backend, lang:rust (sonnet): approve-with-changes, low only; drop guard `deliberate: not needed`, test bound fixed.

<!-- panel: repos=greenbelay reviewers=architect,backend,lang:rust,po,tui,unix body-sha=fe26436ca2c5 -->
