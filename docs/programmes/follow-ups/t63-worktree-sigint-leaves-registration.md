+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Stop `worktree start` leaving a registered worktree on SIGINT

## Question

`greenbelay worktree start` creates the worktree with `git worktree add`, then
runs the bootstrap. A SIGINT during the bootstrap leaves the worktree
registered and half set up. Recovery is `greenbelay worktree finish --abandon`.
Should start roll back its own `worktree add` on SIGINT, or print the recovery
line it leaves behind?

## Look at

- `greenbelay worktree start` and its bootstrap step (t03, decisions
  `docs/programmes/mechanical-verbs/t03-worktree-verbs.md`, Resolution).

## Answer looks like

- An interrupted start either removes what it created, or prints the exact
  `finish --abandon` command, and a test interrupts the bootstrap and checks
  which of the two happened.
