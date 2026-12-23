---
status: done
branch: prog/follow-ups/ornery-bluff-parse-a-land-refusal-kind-for-journal-tags
repos: [greenbelay]
ticket: greenbelay:follow-ups/ornery-bluff-parse-a-land-refusal-kind-for-journal-tags
plan-id: p-01MAH4J6AZ9MXFKAEJKHHN1CND
---
# Parse a land refusal kind for journal tags

## Review panel

👉 **Decide:** none — the driven ticket's plan, `land-refused=` holds only three values.
📍 greenbelay · 1 phase · next: implement. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** all three tags tested; `--workspace` checks; release note merged into Phase 1.
📄 Full reviews: [sidecar](2026-12-23-land-refusal-kind-journal-tag.reviews.md)
**Verdicts:** 4 approve-with-changes, round 2: 2 approve; words 310 → 386 (×1.25); merge 1.
⚠ codex: exit 1 twice, usage limit until 12:05; no final review.

## Picture

```
greengate `land --dry-run --json`  (status "refused")
  reason: JSON field, else a stderr line, else a fixed sentence
        |
        v  land::read_answer parses it ONCE
  RefusalKind { BehindBase | ForeignTip | Other(wording) }
        |                          |
        v                          v
  denial lead (refusal_lead)   journal excerpt (lead_with_refusal)
  wording + Fix: line          land-refused=behind-base|foreign-tip|other
```

The wording is parsed into a kind once; only the denial keeps free text.

## Goal

The `land-refused=` journal tag only ever holds `behind-base`, `foreign-tip` or
`other`. Today a reason read from stderr is tagged by its first word
(`land-refused=the`).

## Non-goals

No change to what is judged or denied, to the denial's wording, or to the other
`land-refused` decline codes (`Decline("land-refused")`). Old journal lines are
left as they are.

## Code review

- greenbelay: backend, lang:rust, unix, tui

## Behaviour

- A JSON or stderr reason that is `behind-base` or `foreign-tip` (a trailing
  `.` ignored) is that kind; anything else is `Other`, keeping its wording less
  any trailing `.`. `Answer::Refused` keeps the raw string.
- The denial lead still says `The gate refuses this land: <reason>.` and the
  same `Fix:` line per kind. A trailing `.` on an `Other` wording is still
  trimmed, so the lead never ends in `..` (tested with a stderr reason ending
  in `.`).
- The journal excerpt says `land-refused=other` for every `Other`.

## Phases

- [x] Phase 1 — `RefusalKind` parsed in `read_answer`, lead and tag keyed on it,
  with tests: `crates/greenbelay-guard/src/land.rs`,
  `crates/greenbelay-guard/src/push_target.rs`,
  `crates/greenbelay-guard/src/assertions/land_retry.rs` (test fixture only),
  and the release note in `CHANGELOG.md`. Gate: `cargo test --workspace`,
  `cargo clippy --workspace --all-targets -- -D warnings`.

## Decision log

- 2026-12-23 — `Other` keeps the gate's wording, because the denial prints it;
  only the tag drops it. decided-by: agent (ADR-0080)

## Verification

- Phase 1: a refused dry-run with the stderr-only reason `the tree is dirty.`, led
  through `lead_with_refusal` → excerpt `land-refused=other`, lead holds the
  wording → excerpt `land-refused=other`, lead `The gate refuses this land: the tree is dirty.`
- Phase 1: the `behind-base` (with and without `base`), `foreign-tip` and `Other`
  leads → their first line and `Fix:` text unchanged, every line at most 80
  columns → the four literal texts match, no line over 80
- Phase 1: `behind-base` and `foreign-tip.` read by `read_answer` and led through
  `lead_with_refusal` → excerpt exactly `land-refused=behind-base` and
  `land-refused=foreign-tip`; a stderr sentence ending in `.` → no `..` in the
  lead → both excerpts exact, one `.` in the lead

Gate, before the rebase onto #641 and later: clippy passed at the commit.
`cargo test --workspace --no-fail-fast`: every suite passed but four SIGINT tests of
`tests/worktree.rs`, which this change does not touch. The run was queued with
`greengate slot run --detach`. The same test binary passes all four with SIGINT at
its default and fails all four with it ignored, so the detached run is the likely cause.

## Implementation review

- implementation-review (opus): approve-with-changes, test match arms fixed, plan closed here (89k, 41 s); Delta approve-with-changes, code resolved (25k, 24 s).
- lang:rust (sonnet): approve-with-changes, two methods now `pub(crate)` (49k, 35 s); Delta approve (16k, 13 s).
- backend (sonnet): approve (55k, 28 s).
- unix (sonnet): approve (47k, 28 s).
- tui (sonnet): approve (47k, 32 s).

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=1701894007a4 -->
