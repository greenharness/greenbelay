+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Tidy the programme pass module

## Question

The 6.26.0 programme-pass reviews (PR #403) carried three findings, none of
them blocking:

1. `programme` imports `git`, `checkout_names` and `first_plan` from
   `preview`, and `preview` imports `programme`, so the two modules import
   each other (architect). Move the three helpers to a small shared module
   that both import.
2. In `map_git`, the `wait()` after a successful read is not bounded by the
   shared deadline (rust, unix). Poll `try_wait` until the deadline instead.
3. No test covers an expired deadline (backend). Add a unit test of `map_git`
   with a deadline already past, expecting a miss.

## Look at

- `crates/greenbelay-process/src/programme.rs` (`map_git`, `Reaped`)
- `crates/greenbelay-process/src/preview.rs`
- `docs/plans/2026-12-07-programmes-approval-covers-ticket-previews.md`, Implementation review

## Answer looks like

A PR with the helpers moved, the wait bounded, and the deadline test, shipped
in a greenbelay patch release.
