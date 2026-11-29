---
status: done
branch: prog/follow-ups/f179-greenbelay-release-revived-resume
repos: [greenbelay]
adrs: [ADR-0080, ADR-0088]
plan-id: p-01M8K4VEACM7207X36FPRQ4Z5V
---
# The stale review names its dropped round

## Review panel
👉 **Decide:** none — approve if naming a dropped resumed round in the stale reason, plus the two reader tests, is the whole follow-up.
📍 greenbelay · 1 phase · next: Phase 1, then the release. Panel: backend, lang:rust, tui, unix (opus), codex (gpt).
**Changed by review:** scanner API kept private; only the pushed tree's rounds, named before the delta command; ids escaped and capped.
**Verdicts:** round 2: 2 approve, 2 approve-with-changes; codex approve-with-changes; 5 carried; words 653 → 832 (×1.27, high exempt); remove 0, merge 0.
📄 Full reviews: [2026-11-29-stale-review-names-dropped-round.reviews.md](2026-11-29-stale-review-names-dropped-round.reviews.md)

## Picture

```
 implementation-review push, review=stale
 ----------------------------------------
 transcript: launch(tree A) ... SendMessage toolu_X (block tree B)
                                  |
            answer names the agent + own notification?
               yes -> round on B (as since #356)
               no  -> dropped: today the stale line says only
                      "read tree A; this push carries tree B (stale)."
                      after: "... (stale). A resumed round was not
                      counted: SendMessage toolu_X to <agent> (<why>)."
```

The picture shows the one change: a dropped resumed round, which today
leaves no trace, is named in the stale line.

## Goal
decisions follow-ups f179. greenbelay#356 (f133) made a `revivedAgentId`
answer start a resumed review round, unreleased; its Outcome carried two
follow-ups: a trace in the stale message when a resumed round is dropped
(tui review, low), and revived-only tests for the other two readers of the
resumable scanner, push-browser-check and plan-apply. This plan does both;
the release (tag-release) follows its merge and ships #356 with it.

## Non-goals
- No change to what counts as a round: the three-way agreement of #356
  stays, and a dropped round still does not pass the push.
- The dropped-round line is said by implementation-review's stale message
  only; the profile, plan-review and browser-check messages stay as they are.
- The `review=missing` message does not name dropped rounds.
- The journal excerpt (`tree=… review=stale verdict=-`) does not change:
  the trace is in the reason, which a person or agent reads.

## Code review
- greenbelay: backend, lang:rust, tui (unix left out: no argument, exit-status or stream change)

## Behaviour
- API: `scan` returns a private `Scanned { completed, dropped }`; `completed_agents` and `completed_agents_resumable` keep their signatures; a new `plan_review::resumable_rounds` exposes `dropped` (id, to, message, why), read only by a new `implementation_review::dropped_in(transcript)` (main + side transcripts) next to `reviews()`, whose signature does not change.
- The resumable scanner also reports each dropped round: a `SendMessage`
  to an agent launched under the prefix, answered (its tool result came
  back), that did not become a counted round, with why:
  `its answer did not name that agent as resumed` (the resumed id, or the
  revived one when the resumed id is absent or null, is not the `to`), or
  `no notification of its own yet` (the round started but no task
  notification with its tool-use id and agent id arrived).
- An unanswered `SendMessage`, or one to an agent not launched under the
  prefix, is not reported: it never was a round.
- When implementation-review says `review=stale` for repository `R`, and a
  dropped round's message carries a TREE block for `R` at the pushed tree in its header (main
  or side transcript), the reason names each such round right after
  `(stale).` and before the carry-over and delta sentences, so the
  `review-brief --interdiff` command stays last: `A resumed round was not
  counted: SendMessage <tool-use id> to <agent id> (<why>).` for each of the
  last 3 (side transcripts first, then the main one, each in line order),
  preceded by `N earlier resumed rounds are not shown` (`round is` for one).
  Its next step is said once: `A fresh launch on this tree counts.`, or, for
  a round that may still be running, `Wait for its notification; if it ended
  without one, a fresh launch on this tree counts.`; with more than one
  named, after `For the last:`. Both ids are printed cut to 64 characters
  and then control characters escaped. With none, the message is as today.

## Phases
- [x] Phase 1 — the scanner reports dropped rounds, the stale message names
  them, revived-only tests for the other readers:
  `crates/greenbelay-process/src/plan_review.rs`,
  `crates/greenbelay-process/src/implementation_review.rs`,
  `tests/implementation_review.rs`, `tests/push_browser_check.rs`,
  `tests/plan_apply.rs`, `docs/implementation-review.md`, `CHANGELOG.md`,
  `.adr/packs/decisions.pack` (the fleet pack refresh, its own commit)

## Decision log
- 2026-11-29 — the next step is said once per reason, not after each round:
  a round that may still be running says to wait, since a fresh launch
  would duplicate the reviewer (tui, round 1).
- 2026-11-29 — the trace goes in the reason and not the excerpt: the
  excerpt's fields are parsed by journal readers (`review=…`), the reason
  is prose for the reader of the refusal.

## Verification
- Phase 1: a `resumedAgentId` naming another agent on a SendMessage
  carrying the new tree's block → Advise, `review=stale`, and the reason
  names that SendMessage's id, the agent id and `did not name that agent`
  → a test in `tests/implementation_review.rs`.
- Phase 1: a resumed round whose notification never arrives → the reason
  names the id and `no notification of its own yet` → same file.
- Phase 1: a dropped round whose block names another repository, and an answered SendMessage to an agent not launched under the prefix → no sentence → same file.
- Phase 1: four dropped rounds, one agent id holding a newline → the
  formatter names the last 3 in order, `1 earlier resumed round is not shown`, no newline →
  a unit test in `implementation_review.rs`; the stale sentence comes
  before the delta sentence → `tests/implementation_review.rs`.
- Phase 1: the existing stale tests with no SendMessage → the reason has
  no `resumed round was not counted` sentence → same file.
- Phase 1: a browser check launched on the old tree, resumed with a
  `revivedAgentId`-only answer on the pushed tree's block → push Silent and
  pass file; a revived id naming another agent → Advise whose reason names the older tree →
  `tests/push_browser_check.rs`.
- Phase 1: a plan-review round 2 resumed with a `revivedAgentId`-only
  answer → its patches resolve, `round` 2 → `tests/plan_apply.rs`.

## Implementation review
- implementation-review: approve-with-changes, then approve-with-changes, then approve (three trees); fixed the no-SendMessage absence assertion, the phase tick, the plan text vs code; candidates all fine; ~74k/45k/46k.
- code-review-backend: approve; low (cut before escape) fixed; "last 3" is per file, side first, as the docs say; an unreadable file adds none, `deliberate: it only explains a refusal`.
- code-review-language (rust): approve-with-changes, then approve; escape cut fixed; public `Scanned`, `Display` and one read per file `deliberate: the plan pins Scanned private, two strings per reason`.
- code-review-tui: approve-with-changes twice, then approve; a pending round says wait, singular count, next step once (after `For the last:` only for several rounds), id cut before escape.

## Outcome
Observed before the push: the stale reason names a dropped resumed round (`a_revived_answer_naming_another_agent_resumes_nothing`, pending, other repo, stranger, order before the delta command, formatter cap and escape, marker-free answer red without the prefilter); push-browser-check and plan-apply read a `revivedAgentId`-only answer (`a_check_revived_on_the_pushed_tree_binds_it`, `round_two_patches_resolve_from_a_revived_resume`). Carried: a round whose notification names another agent reads as "no notification of its own yet". The release follows the merge (tag-release).

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix,codex body-sha=52873949819d -->
