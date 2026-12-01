+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# The owner CLI review carries need their fixes

## Question

The implementation review of t02 (`one-owner-per-worktree`, plan
2026-11-24) asked for these fixes in the owner CLI. Which of them are still
open on `main`?

- Releasing an unreadable record, or a gone, stale or cleared-held one,
  exits 0 and steals the claim. It should refuse.
- Two waits racing the push dedupe need a lock.
- A `ps` timeout disables auto-claim for the session; the time-limited
  message is told, but the state is not.
- The `Continued` flag and its option become an enum.
- `take_over` returns a typed error.
- Option names and placeholders are reviewed.
- A distinct exit code for a failure.
- `--` ends options.
- One `Store` construction site.

## Look at

- `docs/plans/2026-11-24-one-owner-per-worktree.md`, `## Implementation review`.
- The owner CLI in `src/` (`owner claim`, `owner release`, `take_over`).

## Answer looks like

- Each item is either fixed, with a test that fails before the fix, or
  recorded as `deliberate: <reason>` in the plan.
