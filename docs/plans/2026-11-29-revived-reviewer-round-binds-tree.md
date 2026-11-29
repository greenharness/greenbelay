---
status: done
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
- [x] Phase 1 — accept `revivedAgentId` when `resumedAgentId` is absent,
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
  before the fix (`review=stale`) → `a_reviewer_revived_on_a_new_tree_passes_that_tree`
  passes (Silent, pass file for the new tree, main and side transcript); with
  the 6.18.4 predicate restored it fails at its first assertion
  (`implementation_review.rs:1311`), the side-transcript half not reached.
- Phase 1: a `revivedAgentId` naming another agent → still `review=stale`
  → `a_revived_answer_naming_another_agent_resumes_nothing` passes (Advise,
  `review=stale`). Also `a_null_resumed_id_falls_back_to_the_revived_one`
  (null → Silent, pass file) and `a_non_string_resumed_id_does_not_fall_back`
  (`resumedAgentId: 1` → Advise, `review=stale`; it failed before the
  null-or-absent predicate, which the first draft got wrong).
- Phase 1: `resumedAgentId` = another agent and `revivedAgentId` = `to` →
  still `review=stale` (the present field decides); red against an
  either-field predicate → `a_resumed_id_naming_another_agent_is_not_overridden_by_a_revived_one`
  passes; with `resumed == to || revived == to` it fails
  (`implementation_review.rs:1372`).
- Phase 1: a plan-review panel round resumed with `revivedAgentId` only
  (`tests/plan_review.rs`) → counted as a round →
  `a_revived_reviewer_counts_on_the_block_in_its_message` passes (Silent).
  The full workspace suite passed before the closing commit (20 test
  binaries, 0 failed); push-browser-check and plan-apply read the same
  scanner and have no revived-only test of their own (carried).
- Phase 1: replay of the real t25 side transcript cut at line 536 through
  the built `greenbelay` for decisions tree `828874a1…` → the round is read
  as a review of that tree → a probe test over the real cut (not kept)
  printed `decisions c4629d7cf8ef approve-with-changes` and
  `decisions 828874a13974 approve` with the fix, and only the first with
  6.18.4's `plan_review.rs`.

## Implementation review
- implementation-review: approve-with-changes, then approve (rounds 1–3 on three trees); fixed the unticked box, the unfilled results, the pack in Phase 1's files and the non-string fall-through; ~47k, ~30 s per round.
- code-review-backend: approve; low (non-string test) fixed; carried by ancestry.
- code-review-language (rust): approve-with-changes, then approve; side effect in `map` fixed; shared test setup `deliberate: a style choice`.

## Outcome
Shipped: `revivedAgentId` stands in for an absent or null `resumedAgentId`;
a present one decides alone. Not shipped: a trace in the stale message when
a resumed round is dropped (tui, follow-up), tests for the browser-check and
plan-apply readers (carried), the release (the next greenbelay patch).

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix,codex body-sha=966e905208d7 -->
