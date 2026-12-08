+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: not load or the sleep: a page mtime in the first millisecond of a second was read as a whole-second filesystem, so an older page bound; fixed in production, and the test now sets the page's age.

The recorded failures had an empty hook answer: the preview was bound.
`printed_by_this_call` took `mtime_ms % 1000 == 0` as "whole seconds" and
compared seconds only. Instrumented, 5 of 6,000 runs failed, every one with a
page mtime under 1 ms past a second. The comparison is now `written_before`,
keyed on `subsec_nanos() == 0`, with three unit tests; the first-millisecond
one failed against the old rule. The unchanged sleep test then passed 6,000
of 6,000 against the fix. The integration test sets the page 60 s old instead
of sleeping, and fails at `NOT bound` when `written_before` returns false.
Plan: `docs/plans/2026-12-08-preview-page-written-first-millisecond.md`.
