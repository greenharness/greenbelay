+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# an owner record reads `live` while the registry catches up after a /clear

## Question

[t32](t32-ticket-only-owner-claim.md) made `owner claim` and release name the
session by `CLAUDE_CODE_SESSION_ID`, keeping the registered process. After a
`/clear` the registry file for that pid can still name the previous session,
so `host_session::liveness_in` reads the record as `cleared`. Should it read a
record whose pid and start time match a registry file that names another
session as `live`, until the registry catches up?

## Look at

- `host_session::liveness_in` and its tests
- t32's Resolution, the unix panel blocker decided by the agent (ADR-0080)
- [t06](t06-one-owner-day-7.md): the `live` lines measured against the registry

## Answer looks like

A merged change in which a record whose pid and start match a registry file
reads `live` while the registry lags, or a Resolution that explains why
`cleared` stays, with a test for the lagging case.
