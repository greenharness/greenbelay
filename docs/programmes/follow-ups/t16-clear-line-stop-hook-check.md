+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: dropped; no session in 7 days opened with the phrase, so step 0 holds the rate down and no Stop-hook check ships.

Measured 2026-12-05 over the local transcripts under `~/.claude/projects`
modified in the last 7 days (2506 files, this machine only):

- sessions opening with "did not finish before the previous session ended":
  0. The 8 files that contain the phrase quote this ticket or its measure
  in discussion text; none is a session's opening message. Nothing in
  origin/main or the relais plugin produces the phrase.
- clear lines (`safe to /clear; next`) in assistant text: 110. Of those,
  27 also carry `stopped:` in the same message: 28 `stopped:` lines in all,
  about 0.25 per clear line. `stopped: none` is the usual form; a `stopped:`
  line lists a task step 0 stopped on purpose, not a failure.

Decision: the check is dropped. The failure it would backstop has not
appeared in 7 days, and step 0 is what would stop it. Re-open if a session
does open with the phrase: set `status = "open"` in this ticket's front
matter.

The ticket named the plan's Decision log for the counts; no plan on
origin/main carries this measure, so the counts are recorded here.
