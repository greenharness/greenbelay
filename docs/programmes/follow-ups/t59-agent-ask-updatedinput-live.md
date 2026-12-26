+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# What a default-mode session shows for an Agent launch under ask + updatedInput

## Question

t48 (PR #509) made a `fix` rewrite in `dontAsk` a `deny`, and left `ask` +
`updatedInput` for the other modes. Its Resolution records that no interactive
session was available to a ticket agent, so what Claude Code shows a person for
an Agent launch under `ask` + `updatedInput` in a default-mode session was never
observed. What does that prompt show, and does the person's answer run the
rewritten input?

## Look at

- `on_agent` in `src/hook.rs` and `RewritePermission::for_mode` in
  `crates/greenbelay-guard/src/decision.rs`: the `Decision::Rewrite` an Agent
  launch emits in `default` mode.
- A live default-mode session (a person's own terminal, not a ticket agent)
  launching a subagent that a `fix` rule rewrites: the prompt text, whether the
  corrected input is shown, and what runs after approval.
- The journal's `fixed` rows for an Agent launch in that session, against the
  same launch's outcome.

## Answer looks like

A note in the Resolution of this ticket recording the observed prompt (its text,
whether it shows `updatedInput`, and whether approval runs the rewritten input).
If the prompt does not show the rewrite, a follow-up for the Agent `fix` path in
default mode, filed from here.
