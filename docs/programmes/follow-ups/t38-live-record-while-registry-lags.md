+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: `cleared` stays: pid and start time cannot tell a lagging registry from a real `/clear`, and reading both as `live` would block a reclaim.

- Plan: [2026-12-12-live-record-while-registry-lags](../../plans/2026-12-12-live-record-while-registry-lags.md).
- A registry file carries a session id, a pid and a start time, with no update time. A record naming B beside a file naming A (lag after `/clear`) has the same shape as a record naming A beside a file naming B (a real `/clear`). Reading the first as `live` reads the second as `live`, and a `cleared` record is the one another session may reclaim (`Verdict::Reclaim`).
- Cost, accepted: while the registry lags, the live owner reads `cleared`, so another session may reclaim its claim (a concurrent-writer window). Its length is not measured.
- Test: `a_lagging_registry_reads_cleared_until_it_catches_up` in `crates/greenbelay-guard/src/host_session.rs` pins `Cleared { now: "old" }` while the file names the old session, and `Live` once it names the new one.
- decided-by: agent (ADR-0080); reopen: set status = "open" in docs/programmes/follow-ups/t38-live-record-while-registry-lags.md
