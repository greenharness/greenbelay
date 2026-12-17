+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# worktree verbs: typed errors and a command enum

## Question

The verbs stop and refuse with stringly errors and name their subcommands as strings. Should they use typed errors and a command enum, as the other verbs do?

## Look at

- `greenbelay worktree start|finish` (greenbelay#538, v6.33.0) and the Resolution of
  `t03-worktree-verbs` in the decisions repository's mechanical-verbs programme.

## Answer looks like

A PR with typed errors and a command enum that keeps the exit codes (0, 1, 2, 3) and JSON unchanged, with the existing tests green.

## Resolution

gist: `worktree start|finish` name the verb with an enum and return a typed `GitError` from git and fetch; exit codes, stdout, stderr and JSON are unchanged.

`Verb { Start, Finish }` is resolved once in `parse`; `GitError` (`Failed`, `Unrunnable`, `FetchTimeout`, `Stderr`, `NotRun`) renders the old strings byte for byte. A before/after against `main` on a failing fetch is identical. Plan: `docs/plans/2026-12-17-worktree-verbs-typed-errors.md`.
