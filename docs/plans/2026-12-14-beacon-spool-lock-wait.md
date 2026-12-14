---
status: active
branch: prog/blue-factory/t91-spool-lock-drop-count
repos: [greenbelay]
adrs: []
ticket: blue-factory:blue-factory/t91-spool-lock-drop-count
plan-id: p-01M9SNMGBYTV9Z01857S97AR5Y
---
# Wait briefly for the beacon spool lock

## Review panel

none — approve if a bounded 200 ms wait is the right answer to 0.16% drops.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, unix, tui (sonnet).
**Changed by review:** test seam `append_line_within`; hook-cost and post-release measure stated.
**Verdicts:** 4 approve-with-changes; round 2: 2 approve-with-changes, 5 carried into implementation (cfg of `LOCK_WAIT`, 0-gap threshold wording); remove 0, merge 0.

## Goal

A beacon is written, not dropped, when another writer holds the spool lock for
a moment (blue-factory t91; t39 found 15 of 9,318 firings, 0.16%, in the
journal but not the spool, in same-second clusters).

## Decisions

- **Wait-then-drop, not count-only.** The lock is held for one rotate-and-append
  (microseconds to a few ms), so a short bounded wait turns the t39 drops into
  writes. Counting would need its own durable counter, which has the same
  contention problem, and still loses the beacon. A wait of 200 ms (8 retries
  of the 25 ms pause) bounds the hook cost to one wait per beacon, only while the lock is held; a lock held longer than that
  (a stuck process) still drops, and the guard is unaffected.
- No new doctor line: after the change the journal-to-spool gap in t39's
  measure is the check; `Dropped::Contended` stays for the timeout.

## Change

- In `crates/greenbelay-guard/src/beacon.rs`: `beacon::append_line` takes the lock with `LOCK_WAIT` (200 ms) instead of zero.
- Add `pub const LOCK_WAIT: Duration = 200 ms` beside `LOCK_FILE`; the wait
  sleeps between tries (25 ms pause), never spins, and prints nothing.
- Tests: a thread holds the lock (taken before it starts) and releases it after
  80 ms while `append_line` runs, which writes the beacon. The existing
  held-lock test keeps the drop case through a parameterised wait (60 ms), so
  it stays fast; the lock stays held for the whole call, no timing past the wait.

## Verification

`cargo test -p greenbelay-guard beacon`; reverting `LOCK_WAIT` to zero must fail the new test. After release, re-run t39's journal-to-spool measure; expect a gap below its 0.16% baseline.

## Phases

- [ ] Phase 1: wait for the lock and test it (`crates/greenbelay-guard/src/beacon.rs`).

## Non-goals

No counter, no new doctor line.

## Code review
- greenbelay: backend, lang:rust (unix, tui left out: no output change)

## Full reviews (reference)

Round 1 backend, lang:rust, unix, tui: approve-with-changes (LOCK_WAIT definition, racy test, slow existing test, hook cost, post-release measure); applied. Round 2 backend, lang:rust: approve-with-changes, medium only: private `append_line_within` seam (done in code), cfg gating of the const (carried), 0-gap threshold (carried).

<!-- panel: repos=greenbelay -->
