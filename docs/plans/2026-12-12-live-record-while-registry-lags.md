---
status: done
branch: prog/follow-ups/t38-live-record-while-registry-lags
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t38-live-record-while-registry-lags
plan-id: p-01M9M1J7T2QQ1MY4V6ZKC8FMZB
---
# A record read while the registry lags stays cleared

## Review panel

👉 **Decide:** none — taken by the agent (ADR-0080): `cleared` stays, a test pins the lagging case.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** the concurrent-writer cost is stated; the test builds `Recorded` directly; assertions carry state messages.
**Verdicts:** round 2: 4 approve; 3 carried (mutation check, rename-based rewrite, naming the verdict test); words 281 → 384 (×1.37, fixes of unsupported statements); remove 0, merge 0.

## Picture

```
record names B | file (pid, start) names A  ->  cleared { now: A }
record names B | file names B                ->  live
```

The lagging state reads `cleared` until the registry file names B.

## Goal

Answer t38: a record whose pid and start time match a registry file that names another session keeps reading `cleared`. Pin the lagging case with a test and write the Resolution.

## Why `cleared` stays

- The registry file carries a session id, a pid and a start time, with no update time. A record naming B beside a file naming A (registry lagging after a `/clear`) has the same shape as a record naming A beside a file naming B (a real `/clear`, the old owner).
- Reading the first as `live` means reading the second as `live` too, or adding a guess. A cleared record is reclaimable (`Verdict::Reclaim`, `owner.rs`, covered by its own verdict test); a wrong `live` would block that reclaim until the process dies.
- The cost of the lag: while the registry lags, the live owner reads `cleared`, so another session may reclaim the claim while it still works (a concurrent-writer window). It is accepted because the opposite reading would block a real reclaim after `/clear` until the process dies. The lag duration is not measured; the test pins the behaviour, not the window.

## Non-goals

- No change to `host_session::liveness_in` or its callers.

## Code review

- greenbelay: none — one test and a ticket Resolution, no behaviour change

## Phases

- Phase 1: a test in `crates/greenbelay-guard/src/host_session.rs`: a `Recorded` naming session `new` (built directly, no process-environment mutation) with a temp-dir registry file for the same pid and start naming `old` reads `Cleared { now: "old" }`, and reads `Live` once the file names `new`. Each assertion carries a message naming its state (for example "registry lags: record names new, file names old, expected Cleared"). Resolution written in `docs/programmes/follow-ups/t38-live-record-while-registry-lags.md`. The new test adds the lag-then-catch-up transition; `the_five_states_and_a_foreign_bad_file` already pins a plain `Cleared`.

## Verification

`cargo test -p greenbelay-guard host_session`: record `new`, file (same pid and start) naming `old` -> `Liveness::Cleared { now: "old" }`; rewrite the file to name `new` -> `Liveness::Live`; the new test reads `ok`.

## Implementation review

- implementation-review (opus): approve; one low finding, the `t38:` comment prefix, kept as `deliberate: the ticket id says where the lag case was decided`; candidate ruled fine.
- Observed: `greenbelay quiet -- cargo test -p greenbelay-guard --lib host_session` ok; the new test passes (before its assertion messages were added).

## Full reviews (reference)

- backend: round 1 approve-with-changes (3 fixed), round 2 approve; carried: a mutation check in Verification.
- lang:rust: round 1 approve-with-changes (fixed), round 2 approve.
- tui: approve, approve. unix: approve, approve; carried: the rewrite of the registry file by temp file and rename.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=fe0a5ec5a9d3 -->
