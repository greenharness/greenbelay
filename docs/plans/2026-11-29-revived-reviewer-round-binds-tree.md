---
status: active
branch: prog/follow-ups/f133-resumed-review-delta-binds-tree
repos: [greenbelay]
adrs: [ADR-0080, ADR-0088]
plan-id: p-01M8JE8J9YTSQM15X1VKW0JTKZ
---
# A revived reviewer's round binds its tree

## Review panel
👉 **Decide:** none — approve if reading `revivedAgentId` when `resumedAgentId` is absent is the whole fix.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (opus), codex (gpt).
**Changed by review:** precedence check (present field decides); docs and doc comment; side-transcript and plan-review tests.
**Verdicts:** round 2: 4 approve; codex approve-with-changes; 4 carried; words 621 → 727 (×1.17); remove 0, merge 0.
📄 Full reviews: [2026-11-29-revived-reviewer-round-binds-tree.reviews.md](2026-11-29-revived-reviewer-round-binds-tree.reviews.md)

## Picture

```
 SendMessage answer (toolUseResult)       6.18.4 scan     after
 -----------------------------------      -----------     ------------
 resumedAgentId = to  (+ revived = to) -> round        -> round
 revivedAgentId = to  only (2.1.330+)  -> dropped      -> round
 resumedAgentId = other               -> dropped      -> dropped
 neither                              -> dropped      -> dropped
```

A dropped round leaves the launch's old tree as the reviewer's last
binding, so the push reads `review=stale`.

## Goal
decisions follow-ups f133. In t25 an implementation-review Delta resumed
with `SendMessage` did not bind the new tree at `amont land`; a fresh launch
did. After this change a resumed round counts on its new tree whether Claude
Code answers the `SendMessage` with `resumedAgentId` or only with
`revivedAgentId`, so worktree-task F4b step 6 ("the hook counts a resumed
round on its new tree") is true again. The plan-review panel and the outcome
ledger read the same scanner and get the same fix.

## Diagnosis (2026-11-29)
- **The t25 round.** Driver session `0b8b1bb8…`, ticket agent
  `agent-aedc9353dfc494c98.jsonl`: reviewer `a1335b4100a21b47b` launched in
  the background on decisions tree `c4629d7c…` (line 507, notified 512);
  `SendMessage` to it with the block for `828874a1…` (524); its result (525)
  is `toolUseResult = {"success":true,"message":"Resuming agent a1335b4",
  "revivedAgentId":"a1335b4100a21b47b","pin":{…}}`, with no
  `resumedAgentId`; the round's notification (530) carries
  `<tool-use-id>` = the SendMessage's id and `<task-id>` = the agent. The
  land at 537 was refused; a fresh launch (541) then bound the tree.
- **Root cause.** `plan_review::scan` accepts a round only when
  `toolUseResult.resumedAgentId` equals the message's `to`
  (`crates/greenbelay-process/src/plan_review.rs`, line 906). The round at
  525 has the same agent in `revivedAgentId` only, so it is dropped and the
  push sees the launch's old tree alone (`review=stale`).
- **How common.** Across this Mac's transcripts, 30 SendMessage answers
  carry `revivedAgentId` alone, all from Claude Code 2.1.330 or 2.1.332 and
  all in a side transcript (a subagent resuming its own agent); the other
  3,297 carry both fields, always with the same id, and none carries
  `resumedAgentId` alone.

## Non-goals
- No change to the other two conditions of a round (the agent launched
  under the prefix, the notification's `<tool-use-id>` and `<task-id>`):
  the three-way agreement stays, with `revivedAgentId` standing in for
  `resumedAgentId` only when the latter is absent.
- No skill change: F4b step 6 already says a resumed round counts; it
  keeps preferring a fresh, small `--interdiff` launch.
- No release in this plan; the next greenbelay release carries it.

## Code review
- greenbelay: backend, lang:rust (unix, tui left out: no argument, output or exit-status change; one transcript field read)

## Behaviour
- A `SendMessage` result whose `toolUseResult` has `resumedAgentId` = `to`
  resumes, as before.
- One with no `resumedAgentId` (absent or null) and `revivedAgentId` = `to`
  resumes too. A `resumedAgentId` that is present but not a string does not
  resume, whatever `revivedAgentId` says (ADR-0088: an unrecognised value
  yields no fact).
- One whose `resumedAgentId` names another agent does not resume, even when
  `revivedAgentId` = `to` (the present field decides).
- One whose only id names another agent, or with neither, does not resume.

## Phases
- [ ] Phase 1 — accept `revivedAgentId` when `resumedAgentId` is absent,
  with tests, and the rule's text in the `scan` doc comment and the docs:
  `crates/greenbelay-process/src/plan_review.rs`,
  `tests/implementation_review.rs`, `tests/plan_review.rs`,
  `docs/implementation-review.md`, `.adr/packs/decisions.pack` (the fleet
  pack bump that carries ADR-0088), `CHANGELOG.md`

## Decision log
- 2026-11-29 — fix the hook, not the skill, because the shape is a real
  Claude Code answer (30 times since 2.1.330) and the resume is still read
  from structured fields only (ADR-0088: a host's store is read, a field
  not recognised yields no fact).

## Verification
- Phase 1: the t25 shape (the resume fixture with `resumedAgentId` renamed
  `revivedAgentId`, the test asserting the rename landed and no
  `resumedAgentId` is left), pushed from a main transcript and from a
  driver's side transcript → silent with the new tree's pass file; red
  before the fix (`review=stale`) → <result>.
- Phase 1: a `revivedAgentId` naming another agent → still `review=stale`
  → <result>.
- Phase 1: `resumedAgentId` = another agent and `revivedAgentId` = `to` →
  still `review=stale` (the present field decides); red against an
  either-field predicate → <result>.
- Phase 1: a plan-review panel round resumed with `revivedAgentId` only
  (`tests/plan_review.rs`) → counted as a round → <result>.
- Phase 1: replay of the real t25 side transcript cut at line 536 through
  the built `greenbelay` for decisions tree `828874a1…` → the round is read
  as a review of that tree → <result>.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix,codex body-sha=966e905208d7 -->
