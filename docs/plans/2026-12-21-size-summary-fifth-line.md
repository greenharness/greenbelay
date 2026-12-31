---
status: approved
branch: prog/follow-ups/f313-greenbelay-summary-drops-fifth-size-line
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/f313-greenbelay-summary-drops-fifth-size-line
---
# Session size notice keeps the fifth summary line

## Goal
Since greenspotter 0.23.1 `size summary` prints a shell line too, so a
repository with `[size]` and a shell directory over 800 prints five lines;
greenbelay cut the fifth silently. Show all five and mark any cut.
decided-by: agent (ADR-0080): do both, the cap grows to five and a cut
says so, because the cap still guards against a broken greenspotter.

## Non-goals
- No change to greenspotter, the 200-character cut or the 1 s deadline.

## Steps
1. `SIZE_SUMMARY_MAX_LINES` 4 → 5 in `src/hook.rs`.
2. When non-blank lines exceed the cap, append `… N more line(s) not shown; run
   `greenspotter size summary`` as a last line.
3. Tests: unit (five kept, six marks one cut, seven marks two) and the integration test
   feeding six lines; docs/session-notice.md and CHANGELOG updated.

## Verification
`cargo test size_summary` and `cargo test --test hook size`.

Observed after the last change: `cargo test size_summary` ok (unit tests incl. `five_lines_are_kept_and_a_cut_is_marked`, `one_cut_line_is_marked`); `cargo test --test hook size` ok (incl. the six-line `the_size_summary_is_cut_to_five_lines_of_at_most_200_characters`).

Counts on origin/main `ae7622bf7` (recorded for f505, 2026-12-31):

- `cargo test size_summary`: unit tests `test result: ok. 6 passed; 0 failed`; `tests/hook.rs` `test result: ok. 2 passed; 0 failed`.
- `cargo test --test hook size`: `test result: ok. 12 passed; 0 failed`.
- Full `cargo test`: 64 test binaries, every one `ok`; 1478 passed, 0 failed, 1 ignored in all.
