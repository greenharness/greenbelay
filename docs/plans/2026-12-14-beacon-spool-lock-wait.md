---
status: active
branch: prog/blue-factory/t91-spool-lock-drop-count
repos: [greenbelay]
adrs: []
ticket: blue-factory:blue-factory/t91-spool-lock-drop-count
---
# Wait briefly for the beacon spool lock

## Goal

A beacon is written, not dropped, when another writer holds the spool lock for
a moment (blue-factory t91; t39 found 15 of 9,318 firings, 0.16%, in the
journal but not the spool, in same-second clusters).

## Decisions

- **Wait-then-drop, not count-only.** The lock is held for one rotate-and-append
  (microseconds to a few ms), so a short bounded wait turns the t39 drops into
  writes. Counting would need its own durable counter, which has the same
  contention problem, and still loses the beacon. A wait of 200 ms (8 retries
  of the 25 ms pause) bounds the hook cost; a lock held longer than that
  (a stuck process) still drops, and the guard is unaffected.
- No new doctor line: after the change the journal-to-spool gap in t39's
  measure is the check; `Dropped::Contended` stays for the timeout.

## Change

- `beacon::append_line` takes the lock with `LOCK_WAIT` (200 ms) instead of zero.
- Test: a writer holding the lock for 80 ms while `append_line` runs writes the
  beacon; a lock held past `LOCK_WAIT` still drops it.

## Verification

`cargo test -p greenbelay-guard beacon`
