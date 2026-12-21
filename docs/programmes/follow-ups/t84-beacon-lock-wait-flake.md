+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Steady the macOS flakes in the beacon and lock wait tests

## Question

`beacon::tests::a_lock_released_within_the_wait_still_writes_the_beacon` fails
on macOS CI with `Err(Contended)`. The holder sleeps 80 ms against a
`LOCK_WAIT` of 20 ms. It failed on PR #569 (run 50490210471) and again on
PR #580 (run 50723876816). A rerun passed both times. On PR #584 (run
50741546869) it failed again, and in the same run so did
`lock::tests::a_held_lock_times_out_and_a_released_one_is_taken`, at
`lock.rs:116`: a lock taken with `Duration::ZERO` just after the holder was
dropped came back `None`. Make both tests pass reliably without weakening
what they check.

## Look at

- `crates/greenbelay-guard/src/beacon.rs`: `LOCK_WAIT`, the lock retry loop,
  and the test.
- `crates/greenbelay-guard/src/lock.rs`: `lock_within` and its test, which
  names its directory only by process id.

## Answer looks like

Each test still checks what it checks now. Neither depends any longer on how
the macOS runner schedules sleeps or on a release being seen at once. One way
is for the holder to release on a signal instead of after a timed sleep. Run
each test 200 times in a loop with no failure.
`cargo test --workspace` passes.

## Resolution

gist: both tests wait on a signal and a generous bound, not on a timed sleep.

The beacon test's holder releases on a channel signal; the writer waits up to
30 s and is asserted still blocked before the signal. The lock test names its
directory by process id and a counter, and unlocks by name before the retake.
Each ran 200 times with no failure; the guard crate's tests pass and CI runs the
workspace. No production change.
