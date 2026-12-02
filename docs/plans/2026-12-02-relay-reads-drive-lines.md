---
status: done
branch: prog/drive-only/t08-greenbelay-relay-reads-drives
repos: [greenbelay]
adrs: [ADR-0092]
ticket: relais:drive-only/t08-greenbelay-relay-reads-drives
plan-id: p-01M8TA1S8CRYZ178RT2THGQMMB
---
# Relay reads drive lines

## Review panel
👉 **Decide:** none — approve if one anchored `DRIVE` pattern beside `NAMED` and one nudge sentence is the whole bet.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, lang:rust, lang:typescript, tui, unix (sonnet-5-5).
**Changed by review:** anchored grammar, one comma per separator, partial lists give null; nudge example `<id>,<id>`; Phases merged.
**Verdicts:** round 2 on the final body: 3 approve, 2 approve-with-changes carried; 2 carried (a newline between ids is accepted and a test pins two ids; `tsc --noEmit` in verification); words 524 → 708 (×1.35, fixes to unverifiable statements); remove 0, merge 1.
📄 Full reviews: [reviews](2026-12-02-relay-reads-drive-lines.reviews.md)

## Picture

```
 today                              after this plan
 -----                              ---------------
 driver: resume R S drive: t1,t2    same line
   |                                  |
   `-> relay logs named: null         `-> DRIVE: programme + tickets
 nudge: "<exact first prompt>"     nudge: "... drive: <id>,<id>"
```

A drive line used to be logged as unnamed and never asked for by the nudge; after this plan the relay records its programme and tickets and the nudge asks for it.

## Goal
ADR-0092 makes a driver's handoff name the programme to drive, never one
ticket: ``safe to /clear; next: `resume <repo> <slug> drive: <ticket ids>` ``.
The clear-relay logs such a submit as unnamed (its `NAMED` pattern wants a
ticket id as the third word), and the clear-at-boundary nudge only says
`<the exact first prompt>`, never what a drive line looks like. After this
change a drive submit is logged with its programme and tickets, and the nudge
asks for the drive line. Ticket: drive-only t08.

## Non-goals
- The size-boundary mid-phase line (`resume <repo> <programme> <ticket>:
  mid-phase, <gist>`) stays: ADR-0092 keeps it for a ticket session's size
  handoff, and `size_handoff_remedy` is unchanged.
- The one-ticket resume line is still parsed and logged as before (ADR-0092:
  until t07 to t09 ship, it may still be printed); no refusal on either shape.
- The log write path (read whole, rewrite whole) is unchanged and not made atomic here.
- No change to arming, the countdown or the clear sequence.

## Code review
- greenbelay: backend, lang:rust, lang:typescript, unix

## Behaviour
- `plugin/clear-relay/hooks/register.ts`: `DRIVE` and `NAMED` are built from
  one shared stem source string, so they cannot drift and the `holds-until`
  comment covers both. `DRIVE` is
  `^resume <repo> <slug> drive: <STEM>(?:(?:\s*,\s*|\s+)<STEM>)*\s*$` (at most one comma per separator, so `,,` and `, ,` fail): the whole
  remainder of the prompt must be stems, so trailing prose, a dangling comma,
  an empty item or any non-stem token makes `named` null, never a partial
  list. Ids split on `/\s*,\s*|\s+/`, duplicates collapse in first-seen order.
  `DRIVE` is tried first; `NAMED` cannot match a drive line (no stem is
  `drive`).
- The `submit` log line's `named` is `{repo, programme, ticket}` for a
  one-ticket line (unchanged) and `{repo, programme, tickets: [..]}` for a
  drive line; the `Named` type becomes a union whose shapes forbid each
  other's key (`?: never`), and `namedTicket` is renamed `namedWork`. Null
  for anything else.
- `clear_boundary.rs` command-boundary nudge (the advise note and the deny
  Continue): one added short sentence: in a programme the driver's line is
  `resume <repo> <slug> drive: <id>,<id>` (ticket file stems, comma
  separated, no space; the ready tickets of its own programme, never one
  ticket). The size-boundary text
  (`size_handoff_remedy`) is deliberately unchanged.

## Phases
- [x] Phase 1 — relay, nudge, tests and notes: `plugin/clear-relay/hooks/register.ts`,
  `plugin/clear-relay/hooks/register.test.ts`,
  `crates/greenbelay-process/src/clear_boundary.rs`, `CHANGELOG.md`,
  `docs/rules.md`; two commits (the second answers the implementation review)

## Verification
Observed on tree 02c9e966 (the pushed tree), input → expected → actual.
- `claude plugin test` on `plugin/clear-relay`: 49 pass, 0 fail. Each case reads `named` back from the jsonl log: `resume r s drive: t1` → `{repo:'r',programme:'s',tickets:['t1']}` → as expected; `t1,t2`, `t1 ,t2`, `t1,t2 t3` (three ids), `t1,t1` and `t1,t1 t2` (deduped), `t1 ` → one to three ids as expected; `drive:` with no list, `t1,,t2`, `t1, ,t2`, `t1,`, `,t1`, `t1 and more`, `t1 more words` → `named: null` as expected; a drive line has no `ticket` key and a one-ticket line no `tickets` key (`not.toHaveProperty`); the quoted nudge line with `r`, `s`, `t1`, `t2` filled gives `tickets:['t1','t2']`. A prompt is always one line (`handoffPrompt` reads the last non-blank line), so a newline between ids cannot reach `DRIVE`; the `t1\nmore` case was dropped for that reason (it was tried through the harness and never armed).
- `cargo test -p greenbelay-process clear_boundary`: ok; the command-boundary advise note and the deny Continue both contain `resume <repo> <slug> drive: <id>,<id>` and `<the exact first prompt>`, on one line (`assert_drive_line`); the size notes are unchanged. `cargo test -p greenbelay-guard clear_at_boundary`: ok. The pre-commit gate ran the workspace suite on the feature commit: 178 passed in the last test binary, ok.
- Not run: `tsc --noEmit` (the plugin has no typecheck script; `claude plugin test` compiles it). After release, `submit` lines whose prompt starts `resume … drive:` with `named` null should be 0 over the first week. Nothing outside the plugin test reads `named` (grep on `src`, `crates`, `tools`, `scripts`).

## Decision log
- 2026-12-02 — `named` keeps `ticket` for the one-ticket shape and gains
  `tickets` for the drive shape, so existing counters over `named.ticket`
  keep working and a drive is told apart by the key. A counter treating "named" as `ticket != null` sees a drive line as unnamed, as today.

## Implementation review
- implementation-review (opus): approve-with-changes in round 1; delta fixed the missing cases and the cross-reference comments; plan text landed here.
- backend (sonnet): approve after delta (one shared separator, cross-references).
- lang:rust, unix (sonnet): approve in round 1; lang:typescript approve after delta (`SEP`, a note on `Named`).
- deliberate: the Rust and TS copies of the drive line are two literals pointing at each other; no shared fixture.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,lang:typescript,tui,unix body-sha=d56073e3b579 -->
