+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: agent guidance names under `docs/programmes/` match in any case; every `claude*.md` and `AGENTS.override.md` count, so none gives a records key.

`instructions` compares the ASCII-lowercased path. `docs/programmes/claude.md`
and `docs/programmes/CLAUDE.local.md` give no records key, and
`an_instruction_file_under_docs_programmes_gives_no_records_key` holds a row
for each. A record named `claude-*.md` is asked for review again too, the safe
side. `RULE_FILES` (root files only) keeps its exact-case match.

Plan: `docs/plans/2026-12-23-agent-guidance-names-any-case.md`.
