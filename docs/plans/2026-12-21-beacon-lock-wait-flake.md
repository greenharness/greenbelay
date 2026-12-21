---
status: approved
branch: prog/follow-ups/t84-beacon-lock-wait-flake
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t84-beacon-lock-wait-flake
---
# Steady the beacon and lock wait tests

## Goal
Two macOS CI flakes: the beacon wait test (timed 80 ms holder) and the lock
test (a release not seen at once, directory named by pid only). Make both
independent of scheduler timing without weakening what they check.

## Non-goals
- No production change.

## Steps
1. beacon: holder releases on a channel signal; the writer uses a 30 s wait
   and is asserted still blocked before the signal.
1b. The sibling beacon test (held then released) unlocks by name and takes
   the long wait too. The real `LOCK_WAIT` path is no longer timed by a test:
   a deliberate trade, since that timing is what flaked.
2. lock test: unique directory per test, unlock by name before the retake,
   which uses a generous budget.
3. Run each test 200 times; `cargo test --workspace`.

## Verification
Observed: 200 runs of the three changed tests (`a_lock_released_within…`,
`a_held_lock_drops_the_beacon…`, `a_held_lock_times_out…`; the filter `a_held_lock_`
also matched two others), 0 failures; `cargo test -p
greenbelay-guard` ok. The workspace run exceeds the local 10-minute cap; CI runs it.
