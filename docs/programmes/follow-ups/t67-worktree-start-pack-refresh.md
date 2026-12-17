+++
type = "research"
mode = "hitl"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Decide whether `worktree start` refreshes a stale pack or only reports it

## Question

`worktree start` checks the pack and exits 1 when it is behind origin, so the
agent decides. The t03 build left pack refresh as a probe. Should start refresh
the pack itself when it is behind, or stay a probe that reports it?

## Look at

- t03's Resolution (decisions `docs/programmes/mechanical-verbs/t03-worktree-verbs.md`):
  pack refresh stays a probe, exit 1 when behind.
- The exit-1 cases of `worktree start` in the t02 audit (decisions
  `docs/programmes/mechanical-verbs/t02-worktree-steps-audit.md`).

## Answer looks like

- A recorded decision: refresh in the verb, or keep the probe. If refresh, the
  follow-up ticket for it names the exit code it returns when the refresh fails.
