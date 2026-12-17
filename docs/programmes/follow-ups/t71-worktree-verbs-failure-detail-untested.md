+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# worktree verbs: failure `detail` untested on three paths

## Question

The fetch-timeout, add-refused and unreadable-probe paths of `greenbelay worktree start|finish` were never run against a failing git. Unit tests pin each `GitError` text and `tests/worktree.rs` pins their exit codes and `reason`, but nothing checks the `detail` they print. Should each path get a test that drives a failing git and asserts its `detail`?

## Look at

- The Resolution of [t66](t66-worktree-verbs-typed-errors-command-enum.md) and its final answer's "Not run" line (greenbelay#551).
- `tests/worktree.rs` and the `GitError` variants `FetchTimeout`, `Failed` and `Unrunnable`.

## Answer looks like

A PR whose tests drive each of the three paths with a failing git (a stub `git` on `PATH`, or a fetch that cannot finish) and assert the `detail` text and JSON, or a written reason that the unit tests suffice.
