+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# worktree verbs: timeouts kill only the direct child

## Question

The fetch (60 s), board (120 s) and setup argv (10 min) timeouts kill only the direct child, so a grandchild may outlive them. Should the verb kill the whole process group?

## Look at

- `greenbelay worktree start|finish` (greenbelay#538, v6.33.0) and the Resolution of
  `t03-worktree-verbs` in the decisions repository's mechanical-verbs programme.

## Answer looks like

A PR that kills the process group on timeout with a test using a grandchild, or a written reason to keep it.
