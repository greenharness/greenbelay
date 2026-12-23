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

## Handoff

2026-12-23 stopped for a Mac restart, asked by the person.

- Phase 1 is written, uncommitted, in the worktree `greenbelay-wt-epic-basin`:
  `implementation_review.rs`, `docs/implementation-review.md`, `CHANGELOG.md`
  and the plan's Observed table. A copy of that diff is `epic-basin-wip.patch`
  in the worktree's git directory; the code alone is also
  `~/.local/state/relais/runs/run-6634a23f64bad-8b2e/candidate-latest.patch`.
- Verified: the new rows fail on the old match; 7 focused tests pass on the new
  one; `cargo fmt --check` passes; clippy was stamped by the relais run. The full
  cargo test and the commit hook did not finish (host slot queue).
- Next: claim again, commit the change with this section replaced by a
  Resolution (`status = "closed"`, `gist:` guidance names now match in any case,
  `claude*.md` and `AGENTS.override.md` included), run the implementation review
  with `backend` and `lang:rust`, then `amont land` and merge-when-green.
