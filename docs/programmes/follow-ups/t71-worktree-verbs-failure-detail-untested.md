+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: four `tests/worktree.rs` tests drive the fetch timeout (start and finish), a refused `git worktree add` and an unreadable `git status --porcelain` through a stub git, and pin each `detail` in the JSON and on stderr.

The stub is an `sh` script first on `PATH` that fails one call matched on its full argv and `exec`s the real git for the rest. The fetch timeout runs in about a second through `GREENBELAY_WORKTREE_FETCH_SECONDS`, a test bound (unset, zero or malformed keeps 60 s; its parser is unit-tested). Each test fails when its stub case is disabled. `GitError::Unrunnable` / `NotRun` stay pinned by the unit test alone: a spawn cannot fail for one git call while the earlier ones run. Plan: `docs/plans/2026-12-18-worktree-verbs-failure-detail-tests.md`.
