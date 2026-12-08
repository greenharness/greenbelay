+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# The failed-register preview test flakes under load

## Question

`tests/preview.rs` `a_json_line_printed_before_a_failed_register_is_not_bound`
waits a fixed 20 ms and failed at line 712 in a land rehearsal at load
average 17 (2026-12-06). It passes alone. Make it independent of timing.

## Look at

- `tests/preview.rs` in the crate that holds the test, around line 712
- `t14-review-outcomes-lock-budget-flake.md`, Resolution

## Answer looks like

A PR that replaces the fixed sleep with a condition, with the test shown to
still fail when the behaviour it guards is broken.
