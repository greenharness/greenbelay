+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Explain the four signal tests that failed in the queued workspace run

## Question

Four signal tests in `tests/worktree.rs` failed in a queued background
`cargo test --workspace` run during t89 (PR #598), and passed when the same
binary ran in the foreground (`cargo test --test worktree`, 35 of 35). Is the
failure caused by the slot environment, or is it a flake? The answer decides
whether the signal tests need a fix or only a note.

## Look at

- `tests/worktree.rs`: the four signal tests (SIGINT, SIGTERM and SIGHUP
  cases of `worktree start|finish`, t63 and t65).
- The queued background run's log for t89, if it is still on the slot
  machine. Otherwise rerun the same command through `slot run`.

## Answer looks like

The four tests are named with the cause of their queued-run failure, read from
the log. If the cause is the slot environment, the note names it and the
tests stay as they are. If it is a race, the fix is a test change that
removes the race, with the test run 20 times in a loop and no failure. Either
way the Resolution states the number of runs and the environment for each.
