+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: both symptoms are gone under `relais programme launch`: 228 of 228 ended ticket sessions listed `implementation-review`, and every push credited to a driver was one the driver ran. No code change.

Measured 2026-12-08, from the transcripts under `~/.claude/projects` and `pushes.log`. The journal no longer reaches 2026-12-02 (the oldest file kept starts 2026-12-06).

**What happened on 2026-12-02.** The t08 agent was a `general-purpose` subagent of driver `404ec2ba`, not a session. Its agent listing held only built-in types: `plan-review-backend` answered "not found", and it ran its reviews as `general-purpose` agents. A subagent's hook calls carry its parent's session id, so its `amont land` was refused with "no implementation review of decisions tree 1e23b3f4bdb7 is in this session", and the driver then pushed the branch itself.

**Population since then.** 230 sessions from 2026-12-04 to 2026-12-08 whose brief names their own id and a driver's, found from the transcripts (`launches --prune` deletes records). Two were still running and are left out of the reviewer counts.

**Missing reviewer type: gone.** All 228 ended sessions listed `implementation-review`; none got "not found" for a review agent. 179 launched it. Of the other 49, 24 ended `HELD`, 15 `DONE` and 10 with no report line; why each skipped it was not checked.

**Pushes credited to the driver: gone.** The sessions have their own ids, and `pushes.log` credits the hook payload's id. On ticket branches, 168 rows name the ticket's own session, 11 a driver and 1 another session. All 12 of those were landed by the session credited, from its own main transcript (a driver finishing a held ticket, for example after a preview approval).

**Limit.** A ticket run as an `Agent` subagent of the driver would show both again. The `programme` skill's Drive section forbids that start; nothing in greenbelay detects it.
