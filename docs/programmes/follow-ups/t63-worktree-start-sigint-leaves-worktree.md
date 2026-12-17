+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# worktree start: SIGINT leaves a registered worktree

## Question

An interrupt during `worktree start` (after `git worktree add`, before bootstrap ends) leaves a registered worktree behind; today the way out is `finish --abandon`. Should start clean up after itself on SIGINT?

## Look at

- `greenbelay worktree start|finish` (greenbelay#538, v6.33.0) and the Resolution of
  `t03-worktree-verbs` in the decisions repository's mechanical-verbs programme.

## Answer looks like

A PR that removes the half-made worktree on SIGINT with a test, or a written reason to keep `finish --abandon` as the recovery.
