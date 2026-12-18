+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# seats brief: the hung-stub test leaves a child `sleep`?

## Question

The test that pins the `--seats --brief` total deadline (greenbelay#554, t68) runs a stub greentopo that hangs on every resolve, and relies on `run_bounded_for` (t30) to reap the stub's child `sleep` when the deadline cuts it. That was not re-checked. Does a timed-out stub leave its `sleep` running after the test ends, and if so should the test or `run_bounded_for` kill the process group?

## Look at

- The Resolution of [t68](t68-seats-brief-total-deadline.md) and `docs/plans/2026-12-17-seats-brief-total-deadline.md`.
- [t65](t65-worktree-verbs-timeout-kills-direct-child-only.md), the same question for the worktree verbs.
- `run_bounded_for` in `bounded_run`.

## Answer looks like

A check (run the hang test, then look for a surviving `sleep`) with a fix and a test if one survives, or a closing note that says it is reaped.
