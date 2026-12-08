+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: `git`, `checkout_names` and `first_plan` moved to `repo_read.rs`, the map-read child's wait is bounded by the deadline, and an expired deadline has tests.

`preview` and `programme` no longer import each other: both import the three helpers from the leaf module `repo_read`. In `map_git`, the wait after a successful read is `wait_by` (`try_wait` first, then the deadline, then a sleep of at most 5 ms), and `map_git` returns a miss before spawning when the deadline has passed. One deliberate behaviour change: a child that closes stdout but exits after the shared deadline is now a miss, as a read timeout already was. Tests: `wait_by` on a `sleep 5` child with a 50 ms deadline misses in under 2 s; an exited child is a hit even past the deadline; `map_git` on a one-commit repository reads with time left and misses with a past deadline.
