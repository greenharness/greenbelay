+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Match agent guidance names case-insensitively

## Question

`implementation_review::instructions` matches `CLAUDE.md`, `AGENTS.md` and
`GEMINI.md` case-sensitively and misses `CLAUDE.local.md`. So
`docs/programmes/claude.md` or a `CLAUDE.local.md` there would carry a review as
a record (ADR-0118 records key) although an agent loads it as instructions on macOS.

## Look at

- `crates/greenbelay-process/src/implementation_review.rs`: `instructions`,
  and `RULE_FILES` in the same file.
- `docs/plans/2026-12-19-review-survives-edits-never-read.md`: backend's low
  finding, carried into implementation and not applied (branch
  `feat/review-survives-record-edits`).

## Answer looks like

- `instructions` compares lowercased names and matches `claude*.md`, with test
  rows for `claude.md` and `CLAUDE.local.md`.

## Done when

Neither path gives a records key, and the tests show it.
