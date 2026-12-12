---
status: active
branch: prog/follow-ups/t38-live-record-while-registry-lags
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t38-live-record-while-registry-lags
plan-id: p-01M9KT38LAGGINGREGISTRY00000
---
# A record read while the registry lags stays cleared

## Goal

Answer t38: a record whose pid and start time match a registry file that names another session keeps reading `cleared`. Pin the lagging case with a test and write the Resolution.

## Why `cleared` stays

- The registry file carries a session id, a pid and a start time, with no update time. A record naming B beside a file naming A (registry lagging after a `/clear`) has the same shape as a record naming A beside a file naming B (a real `/clear`, the old owner).
- Reading the first as `live` means reading the second as `live` too, or adding a guess. A cleared record is reclaimable (`Verdict::Reclaim`); a wrong `live` would block that reclaim until the process dies.
- The cost of the lag is bounded: the record reads `cleared` until the registry catches up, and the claim can be taken again.

## Non-goals

- No change to `host_session::liveness_in` or its callers.

## Code review

- greenbelay: none — one test and a ticket Resolution, no behaviour change

## Phases

- Phase 1: a test in `crates/greenbelay-guard/src/host_session.rs`: a record naming the session of `CLAUDE_CODE_SESSION_ID` (`new`) with a registry file for the same pid and start naming `old` reads `Cleared { now: "old" }`, and reads `Live` once the file names `new`. Resolution in the ticket.

## Verification

`cargo test -p greenbelay-guard host_session` passes with the new test.
