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
2. lock test: unique directory per test, unlock by name before the retake,
   which uses a generous budget.
3. Run each test 200 times; `cargo test --workspace`.

## Verification
200-run loops for both tests, `cargo test --workspace`.
