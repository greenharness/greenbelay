+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# clear-relay runs a slash next: line as a command

## Question

A handoff whose prompt starts with `/` never reaches the cleared session. On
2026-12-27 at 20:26 session 4a8a451a ended with
``safe to /clear; next: `/loop Babysit the factory's ticket order…` ``; the relay
cleared, then `$.prompt.submit` threw "a text beginning with / would run a
command as the user; run one with $.command.run({ command }) (host check)". The
failure was logged, the cleared session sat idle, and the relais watch read the
log as a stuck relay and started a second session with the same `/loop` (see
relais `sheer-moth`).

How does the relay hand a slash line over, and how does the log name the
session the clear left behind, so a reader can tell it is still alive?

## Look at

- `plugin/clear-relay/hooks/register.ts`, `fire()`: the submit after the clear.
- `$.command.run({ command, args })` (Claude Code hooks API `CommandRunArgs`):
  `args` is everything after the name, as typed.
- `~/.local/state/greenbelay/clear-relay/4a8a451a-e693-419f-b9af-fc440f52b878.jsonl`:
  the failure line.
- autoclear keeps sessions under 200k by clearing them unattended; every clear
  gives the process a new session id, and Claude Code's registry keeps the old
  one only when the name also changes (`formerNames`).

## Answer looks like

A prompt starting with `/name` runs as `$.command.run({ command: name, args })`
and is logged as a `submit`; any other prompt is submitted as before. The
`clear`, `submit` and post-clear `failure` lines carry `successor`, the session
id after the clear, so a reader of the log can follow the live process. Tests in
`register.test.ts` cover both.

## Resolution

gist: clear-relay 0.5.0 runs a slash handoff prompt as that command and names the `successor` session on its log lines (greenbelay#664, merge `ee2d649`, released in v6.39.0).

decided-by: agent (plan relay-follows-its-cleared-session); reopen: set status = "open" in docs/programmes/follow-ups/late-buckle-clear-relay-runs-a-slash-next-line-as-a-command.md
