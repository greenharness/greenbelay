+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# A SendMessage to an ended session is refused or warned about

## Question

A driver's `SendMessage` to `follow-ups/held` reached a session that had ended
(PR #1152's owner). The message sat unread for about an hour and nothing told
the sender. The same day the `work-overlap` hook still listed that name as a
live session in relais, "last seen 17m ago", after its
`f006b0e9-….state` already read `"state":"ended"`.

relais now writes each session's name into its state records and answers a
lookup by name: `relais find-session <name> [--json]` (relais PR #1167, ticket
t54 of its fleet-orchestrator programme). It prints
one line per match with the state and, for an ended session, the RFC 3339 UTC
end time; exit 10 with empty stdout when no state file carries the name.

Should a `SendMessage` to a name whose newest record is `ended` be refused or
warned about, naming the end time, before it goes? And should the `work-overlap`
hook and `greenbelay board` read `ended` from the same record, so they stop
listing an ended session as live?

## Look at

- A `PreToolUse` hook on `SendMessage`: it sees `to`, so it can run
  `relais find-session --json <to>` and read the newest record's `state`.
- The `work-overlap` hook and the `owner` lines of `greenbelay board`
  (`docs/board.md` § `work-overlap`): today they name a session and its `live`
  flag from the claim, not from the relais state record.
- `relais find-session --json` exits 10 with empty stdout for an unknown name.
  A miss does not prove a session never ended: sessions that ended before
  relais#1167 carry no name. The hook must warn on a miss, never refuse on one.
- [t02](t02-three-sessions-one-owner.md): the name-to-session lookup this
  overlaps with.

## Answer looks like

- A `PreToolUse` refusal or warning on `SendMessage` to a name whose newest
  relais state record is `ended`, naming the end time and the next step (read
  the board owner, or ask the person). A miss passes with no warning.
- `work-overlap` and `greenbelay board` print `ended at <time>` for that name
  rather than `live`, read from the same record.
- A piloted check: start a session, name it, end it, then show the board line
  and the hook answering before a send.
