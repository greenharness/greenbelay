+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# worktree start and finish: add --dry-run

## Question

Neither verb has `--dry-run`. Should each print what it would do (the path, the overlap, the finish verdict) without changing anything?

## Look at

- `greenbelay worktree start|finish` (greenbelay#538, v6.33.0) and the Resolution of
  `t03-worktree-verbs` in the decisions repository's mechanical-verbs programme.

## Answer looks like

A PR adding `--dry-run` to both with a no-change test each, or a written reason it is not needed.
