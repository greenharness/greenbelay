+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Kill the whole process group when a worktree verb times out

## Question

`worktree start` and `finish` bound their children: fetch at 60 s, the board at
120 s, one setup argv at 10 min. A timeout kills only the direct child. A
bootstrap that forked its own children (a package manager's workers, say) can
keep running after the verb has reported the timeout. Should each bounded child
run in its own process group and be killed as a group?

## Look at

- The timeout wrapper the worktree verbs use for fetch, board and setup (t03,
  decisions `docs/programmes/mechanical-verbs/t03-worktree-verbs.md`,
  Resolution).

## Answer looks like

- A timed-out child's grandchildren are gone after the verb returns, and a test
  starts a child that forks a sleeping grandchild, lets it time out, and checks
  that no process from it is still alive.
