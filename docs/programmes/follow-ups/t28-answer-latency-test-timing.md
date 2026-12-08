+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# The answer-latency preview test depends on real time

## Question

Noticed by t26's session on 2026-12-08, not yet seen failing:
`the_answer_latency_is_measured_not_read_from_duration_ms` in
`tests/preview.rs` waits 1.1 s of real time and expects a latency of 1 to
3 s, so a slow hook on a loaded host could push it past the bound. Make it
independent of load, or show the bound cannot be crossed.

## Look at

- `tests/preview.rs`, that test and the latency measurement it exercises
- `t26-preview-register-test-flake.md`, Resolution

## Answer looks like

A PR after which a slow host cannot fail the test, with the test shown to
still fail when the latency is read from `duration_ms`; or the measured
reason no change is needed.

## Resolution

gist: the bound could be crossed (sleep plus one hook spawn over 4 s); the test now backdates the ask record an hour and derives both bounds from clock readings around the answer, with no wait.

The test reads the record the PreToolUse hook wrote, checks its time lies
between the test's clock before and after that call, moves it one hour back,
and expects the seconds between that time and the clock around PostToolUse.
A slow host widens the range instead of crossing it (assumes the wall clock
does not step back). Observed: it fails when the seconds are read from
`duration_ms` (4) and when the hook stamps the ask 60 s early, and passes
with a 10 s stall. No production change.
Plan: `docs/plans/2026-12-08-answer-latency-test-no-sleep.md`.
