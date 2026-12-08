+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Ticket agents: missing reviewer type, pushes credited to the driver

## Question

Seen on 2026-12-02 in decisions `project-modes` t08: a driver-started ticket
agent could not launch `implementation-review` (the agent type was not
registered in that session), and the hook attributed the agent's pushes to
the driver's session id. Does either still happen now that tickets start
with `relais programme launch`, and what fixes what remains?

## Look at

- `~/.claude/greenbelay/journal.log*` for 2026-12-02 and for launched
  ticket sessions since
- the implementation-review hook and push attribution in `crates/`
- `t02-three-sessions-one-owner.md` and `t15-plan-review-record-ticket-agents.md`, Resolutions

## Answer looks like

For each of the two symptoms: gone (with the evidence) or a PR with a test
that fails without the fix.
