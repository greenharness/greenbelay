+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# how long does the session registry lag after a /clear

## Question

[t38](t38-live-record-while-registry-lags.md) kept `cleared` for a record
whose pid and start match a registry file naming another session, and
accepted the cost: while the registry lags, the live owner reads `cleared`
and another session may reclaim its claim. Nobody has measured how long the
lag lasts. Is the window short enough to ignore, or does it need a guard?

## Look at

- `host_session::liveness_in` and the registry file's session id after a
  `/clear`
- t38's Resolution: the registry file has no update time

## Answer looks like

A measured lag length over several `/clear`s, and either a Resolution that
accepts it, or a ticket for a guard that does not read a real `/clear` as
`live`.
