+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Steady the macOS flake in the beacon lock-wait test

## Question

`beacon::tests::a_lock_released_within_the_wait_still_writes_the_beacon` fails
on macOS CI with `Err(Contended)`. The holder sleeps 80 ms against a
`LOCK_WAIT` of 20 ms. It failed on PR #569 (run 50490210471) and again on
PR #580 (run 50723876816). A rerun passed both times. Make the test pass
reliably without weakening what it checks.

## Look at

- `crates/greenbelay-guard/src/beacon.rs`: `LOCK_WAIT`, the lock retry loop,
  and the test.

## Answer looks like

The test checks that a lock released within the wait still lets the beacon be
written. It no longer depends on how the macOS runner schedules its sleeps,
for example by having the holder release on a signal instead of a timed sleep.
Run it 200 times in a loop with no failure.
`cargo test --workspace` passes.
