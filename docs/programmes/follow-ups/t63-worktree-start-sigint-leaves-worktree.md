+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: `worktree start` removes its half-made worktree and branch on SIGINT, SIGTERM or SIGHUP (exit 130), so `finish --abandon` is no longer the recovery.

A flag-only handler (hand-rolled `signal`, no new dependency) is read after `git worktree add`, after each bootstrap step and before the status check and pack probe; the setup argv runs in its own process group, killed whole on an interrupt. The JSON reports `worktree_removed` and `branch_removed`; git refusing the removal keeps the tree and names `finish --abandon`. Tests: SIGINT, SIGTERM with a grandchild, a locked worktree. Plan: `docs/plans/2026-12-17-worktree-start-sigint-cleanup.md`.
