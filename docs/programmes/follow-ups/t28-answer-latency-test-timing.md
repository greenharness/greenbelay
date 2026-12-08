+++
type = "task"
mode = "afk"
status = "open"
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
