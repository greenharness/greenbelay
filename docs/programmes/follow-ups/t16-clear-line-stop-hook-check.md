+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
due = "2026-12-03"
+++
# A Stop-hook check at the clear line for unfinished tasks

## Question

At a clear line, a session can leave transcript tasks with no completion
notification and no `TaskStop`. The next session then opens with "did not
finish before the previous session ended". Should a Stop-hook check name
these tasks at advise first?

It is the backstop for the Handoff step 0 in the `worktree-task` skill
(skills v0.24.0). Measure before deciding:

- how many sessions open with "did not finish before the previous session
  ended" per relay, over 7 days;
- how many `stopped:` lines appear per clear line.

## Look at

- The Stop-hook check in `src/hook.rs`.
- The `worktree-task` skill's Handoff step 0.

## Answer looks like

- The two counts are recorded in the plan's Decision log.
- A decision: the check ships at advise, or it is dropped because step 0
  already holds the rate down.
