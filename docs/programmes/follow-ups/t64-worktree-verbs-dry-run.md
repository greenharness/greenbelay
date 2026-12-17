+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: `worktree start` and `finish` take `--dry-run`: every check before the mutating git call runs, nothing is created or removed, and the verdict prints as status `dry-run` (`would start` / `would remove`) with a no-change test each (#543).

Path mode prints one `would …` line, never a bare path. Not predicted, and said so in USAGE: git's own refusal at `worktree add|remove`, `start`'s bootstrap, tree and pack stops, and a branch tip that moves before `would_delete_branch` comes true. The fetch still runs.
