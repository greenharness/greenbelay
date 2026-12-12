+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: the registry names the new session at or before its first transcript event (four `/clear`s), so no lag showed in four samples (registry first by 44 to 642 ms) and `cleared` stays with no guard.

- Method: a `/clear` cannot be driven from a detached ticket session, so the lag was read from the registry files that already hold one. A file's `sessionSince` is when the registry named its current session. The first timestamp in that session's transcript (`~/.claude/projects/*/<session>.jsonl`) is when the session first acted. `sessionSince` minus that first timestamp is the lag; a negative value means the registry was written first.
- Measured on the four registry files on this machine whose `sessionSince` differs from `startedAt` (a `/clear` happened) and whose transcript exists: -642 ms, -44 ms, -413 ms and -46 ms. No sample was positive, so none lagged at all.
- Why this accepts t38's cost: the registry named the new session before its first event (see Limits for what that does not prove). A record naming the new session is written by that session's own tool call, which comes after, so it meets a file that already names it and reads `live`. The window t38 feared (a record naming B beside a file still naming A) did not appear in any sample.
- Limits: `sessionSince` is taken as the time the file was written; that is not confirmed, so a negative difference proves the session id was assigned before the first event, and the registry write is inferred. Four samples, taken after the fact. The first transcript event may be the `/clear` command rather than the first tool call, which makes the margin larger, not smaller. A registry write that is delayed under load would not show here; the `a_lagging_registry_reads_cleared_until_it_catches_up` test still pins that read.
- No guard ticket: the registry file does carry `sessionSince` (when it named its current session), so t38's "no update time" was too strong. A guard could compare a record's own write time with it: a lag has the file named before the record was written, a real `/clear` after. It would need `Recorded` (host_session.rs) to hold a write time and `liveness_in` to read `sessionSince`, neither true today. With no lag measured, that cost is not worth paying.
- decided-by: agent (ADR-0080); reopen: set status = "open" in docs/programmes/follow-ups/t42-registry-lag-length.md
