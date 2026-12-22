---
status: done
branch: prog/follow-ups/t100-gemini-guidance-guards
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t100-gemini-guidance-guards
plan-id: p-01MAFPADX6AJ5KHJ7BFZ4YHBNT
---
# GEMINI.md counts as guidance

## Review panel
👉 **Decide:** none — approve if a missing name in three lists is the whole fix.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:python, lang:rust, tui, unix (sonnet).
**Changed by review:** a rate-tool check that can fail; an isolated hook run; every stale written list named.
**Verdicts:** round 2: 2 approve, 3 approve-with-changes; 2 carried; words 466 → 599 (×1.29, fixes of unverifiable statements); remove 0, merge 0.
📄 Full reviews: [2026-12-22-gemini-guidance-guards.reviews.md](2026-12-22-gemini-guidance-guards.reviews.md)

## Picture
```
 today                          after this plan
 -----                          ---------------
 write GEMINI.md                write GEMINI.md
   --> silence                    --> agent-guidance-written, -shape
 root GEMINI.md changes         root GEMINI.md changes
   --> review pass kept           --> RULE_FILES fingerprint differs
                                  --> review asked again
```

A write to `GEMINI.md` used to pass unnoticed; after this plan it is treated
like a write to `AGENTS.md`.

## Goal
`GEMINI.md` is an instruction file agents load, as `AGENTS.md` and `CLAUDE.md`
are, and `change_cause::is_harness_path` and `implementation_review::instructions`
already say so. The two guidance guards and the review's rule-file fingerprint
miss it. Add it to those three sets.

## Non-goals
- No shared matcher: t92 decided the sets stay apart.
- No `GEMINI.md.tmpl`, no `CLAUDE.local.md`, no case-insensitive match.
- No change to a stance, the 8,192-byte budget or the advice wording.
- The `per_1000` figures stay as measured on 2026-10-13, before this name was
  counted; the recount below says whether `GEMINI.md` writes would move them.

## Code review
- greenbelay: backend, lang:python, lang:rust, tui, unix

## Behaviour
- `agent-guidance-written` advises on a Write, Edit or MultiEdit to a
  `GEMINI.md` at any depth, once per session and file, as for `AGENTS.md`.
- `agent-guidance-shape` treats `GEMINI.md` as always-on: a write that grows it
  past 8,192 bytes is advised; shrinking or equal size passes.
- `RULE_FILES` lists the root `GEMINI.md`, so both fingerprints
  (`rules_fingerprint`, `rules_other_fingerprint`) cover it: a review pass no
  longer carries by patch over a changed root `GEMINI.md`. A repository with no
  root `GEMINI.md` keeps the same fingerprint, so its passes hold. One that has
  it misses its earlier patch-carried passes once. A delta brief (`review-brief`)
  is also refused as rules-changed when the root `GEMINI.md` differs between the
  reviewed head and `HEAD`.
- `tools/agent-guidance-rate.py`, which says to keep in step with the guard,
  counts `GEMINI.md` as its own kind.

## Tests
Each is red before its set gains the name:
- `guidance_paths_are_recognised` gains `r/GEMINI.md`; `kinds` gains
  `GEMINI.md` as `AlwaysOn`.
- `implementation_review.rs` unit table over `RuleFiles::covers`: root
  `GEMINI.md`, `AGENTS.md`, `CLAUDE.md`, `.adr.yaml` are covered by both
  variants; `docs/GEMINI.md` and `README.md` by neither.
- `tests/hook.rs`: a `GEMINI.md` edit from 7,000 to 9,000 bytes gives both
  `agent-guidance-written` and `agent-guidance-shape` advice. This is the
  advice change.
- `tests/implementation_review.rs`: a `GEMINI.md` changed on main, then a
  rebase, makes the review stale, beside the `AGENTS.md` case.

## Phases
- [x] Phase 1 — add the name, its tests and its docs:
  `crates/greenbelay-guard/src/rules/agent_guidance_written.rs`,
  `crates/greenbelay-guard/src/rules/agent_guidance_shape.rs`,
  `crates/greenbelay-process/src/implementation_review.rs`,
  `tests/hook.rs`, `tests/implementation_review.rs`,
  `tools/agent-guidance-rate.py`, `docs/rules.md`, `docs/measuring.md`,
  `docs/implementation-review.md`, `CHANGELOG.md`. Update every written list of
  these sets: the module docs of both guidance rules and of
  `implementation_review.rs`, the `rules_other_fingerprint` doc comment, the
  script's docstring, and both lists in `docs/implementation-review.md` (the
  rules definition and the judged-carry misses).

## Decision log
- 2026-12-22 — exemption from ADR-0079's counted cause: this adds a missing name
  for consistency, not to reduce a counted mistake. The pull request body says
  `Exempt: consistency of the instruction-file lists, no counted mistake`.

## Verification
- The five new cases on the old sets: all failed (`kinds`,
  `guidance_paths_are_recognised`, `root_instruction_files_…`, the hook case,
  the rebase case); with the change they pass.
- A PreToolUse Write of a 9,000-byte `GEMINI.md` to `greenbelay hook`, with a
  temporary config and state directory, no global git config: the built binary
  printed both advices, the installed 6.37.0 none; both exit 0, empty stderr.
- `tools/agent-guidance-rate.py --root <tmp dir>`, one Write to `r/GEMINI.md`
  and one to `r/.claude/agents/x.md`: 1 in each row.
- Recount over the retained transcripts (oldest file 2026-11-19, 417,201 tool
  calls): 0 `GEMINI.md` writes, 180 guidance writes in all.
- `cargo test --workspace --no-fail-fast`: one failure in 69 targets,
  `work_overlap_names_the_plan_of_a_peer_on_master_beside_main`, under a load
  average near 500 (`hook` took 1,358 s); the same binary passes it alone.
  Listed as a leftover in the session report, which the fold files as a ticket.

## Implementation review
- implementation-review (opus): round 1 approve-with-changes (the load flake needs a ticket; exact test command), Delta approve.
- backend: round 1 approve-with-changes (same flake), Delta approve. tui: round 1 approve-with-changes (release note wording), Delta approve.
- lang:python, lang:rust, unix: approve, both rounds.
- Leftover for the fold: a ticket for the load flake.

## Outcome
Shipped as planned: `GEMINI.md` is in the three sets, with the rate tool and
the docs in step. No writes to a `GEMINI.md` exist in the retained transcripts.

<!-- panel: repos=greenbelay reviewers=backend,lang:python,lang:rust,tui,unix body-sha=08a80886280a -->
