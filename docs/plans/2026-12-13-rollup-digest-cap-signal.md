---
status: open
branch: prog/follow-ups/t44-rollup-digest-cap-silent
repos: [greenbelay]
ticket: greenbelay:follow-ups/t44-rollup-digest-cap-silent
plan-id: p-01M9PPS26Q9YGQJRM8KRPRMY93
---
# the roll-up says when its 256-digest cap truncates

## Review panel

👉 **Decide:** none — approve if a journal row `rollup-capped` is the right visible signal for the cap.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** own outcome `rollup-capped` (loss scans read every `rollup-failed`); `n` counts digests; future-drop precedence stated.
**Verdicts:** round 2: 2 approve, 2 approve-with-changes; 7 low carried; words 217 → 304 (×1.4, fixes to wrong statements); remove 0, merge 0.

## Goal

When a fold keeps fewer digests in the `E` line than the second held, the
journal says so, so the possible double count is visible instead of silent.

## Non-goals

No change to the cap (256), the `E` format, `load`, or the counting rule. The
measure stays: the busiest second seen held 15 of 17,800 records.

## Code review

- greenbelay: backend, lang:rust

## Behaviour

`fold_text` records `edge_cut`: the digests the fold-time `truncate(MAX_EDGE)`
cut (length before the cut minus 256, digests carried from an earlier fold at
the same second included; set only there, never by `parse`; not written to the
file; reset each fold). `n` counts digests, not records: up to `n` records at
the watermark second may count twice if it splits again. `fold_generation`
returns `Folded::EdgeCapped(n)`; a future drop keeps `DroppedFuture` and wins
(one loss reason per rotation; the future drop is the graver). `journal::rotate`
writes `F <ts> - - rollup-capped - - - edge-capped-<n>`, a journal row only:
no stderr, no exit-code change. It is a different outcome from `rollup-failed`
because both loss scans (`newest_loss` in `fold_text`, `session_counts_start`)
read every `rollup-failed` row as a deleted generation; here nothing was lost,
so session coverage does not restart. The row is informational: the counts are
written, no action needed. CHANGELOG says so.

## Phases

- [x] Phase 1: `edge_cut` and `Folded::EdgeCapped` in
  `crates/greenbelay-guard/src/rollup.rs`; the `rotate` arm in
  `crates/greenbelay-guard/src/journal.rs`; tests; CHANGELOG line.

## Verification

`cargo test -p greenbelay-guard` passes, including: `fold_generation` of 300
records in one second returns `EdgeCapped(44)` and the roll-up counts all 300;
a rotation over such a generation writes `rollup-capped - - - edge-capped-44`
and no `rollup-failed` row; 256 records return `Counted`, 257 `EdgeCapped(1)`;
folding the same generation again returns `Counted`. Clippy `-D warnings` and `cargo fmt
--check` clean.

## Full reviews (reference)

Round 1: backend, lang:rust, tui, unix all approve-with-changes; the high finding (every `rollup-failed` row is read as a lost generation) is accepted. Round 2: backend, tui approve-with-changes, lang:rust, unix approve.

Carried into implementation: a test that `parse` of an oversized `E` leaves `edge_cut` 0 (done); a doc comment on `FOLD_CAPPED` (done); CHANGELOG quotes the row (done); a fold-twice test guards the `edge_cut` reset (done); a `session_counts_start` check with a `rollup-capped` row (done); the future-drop plus cap case is accepted, not pinned.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=f86e27b1ad8b -->
