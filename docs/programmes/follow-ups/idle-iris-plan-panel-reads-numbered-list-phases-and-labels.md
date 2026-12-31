+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# plan-panel reads numbered-list phases and labels dotted ones

## Question

Filed on 2026-12-31 from decisions follow-ups f442, whose branch
`prog/follow-ups/f442-plan-panel-phases-heading-seats-full-panel` (`1241385d`)
makes `### Phase <n>` headings count as phases. Its session left two gaps:

- A plan that writes its phases as a numbered list (`1. …`) still counts
  `phases:0`. It gets advice naming the two accepted forms, but keeps the
  panel seated from every area. Should `plan-panel` read a top-level numbered
  item under `## Phases` as a phase?
- Low: bullet items labelled `Phase 1.1` and `Phase 1.2` both show as
  `Phase 1` in the advice, while headings keep the full number.

Start after f442's pull request is merged here: both gaps are in the code it
changes.

## Look at

- `scan` in `crates/greenbelay-process/src/file_types.rs`, and
  `crates/greenbelay-process/src/plan_review.rs`.
- `docs/plans/2026-12-31-phase-headings-are-phases.md` on f442's branch:
  Non-goals, Behaviour, and the comparison of old and new over existing plans.

## Answer looks like

A merged PR whose tests feed a numbered-list plan and get `seats=paths`, and
feed `Phase 1.1` and `Phase 1.2` bullets and get both full labels in the advice.
A comparison over the existing plans shows no plan going from paths to areas.
Or a Resolution saying why numbered lists stay unread.

## Resolution
