+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: `worktree start|finish` run the fetch, the board and the interrupt-cleanup git calls each in their own process group and kill the whole group on a timeout.

A grandchild holding the output pipes can no longer outlive the 60 s, 120 s or cleanup deadlines; a timeout still reads `timed out after 60s`. Both verbs install a signal handler before their first fetch: SIGINT, SIGTERM or SIGHUP kills the running group. Landed in #561. Plan: `docs/plans/2026-12-19-worktree-timeouts-kill-group.md`.
