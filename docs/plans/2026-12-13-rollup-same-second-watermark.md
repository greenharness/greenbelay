---
status: done
branch: prog/follow-ups/t43-rollup-same-second-watermark
repos: [greenbelay]
ticket: greenbelay:follow-ups/t43-rollup-same-second-watermark
plan-id: p-01M9PHTKRK7MGEN70YHAQDJ0CQ
---
# the roll-up counts each record once when a second splits a rotation

## Review panel

👉 **Decide:** none — approve if a digest set at the watermark second is the right exactly-once fix.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** rule reworded (skip folded, count the rest); `E` replaced or extended and written with `W`; reuse `owner::fnv1a64`.
**Verdicts:** 3 approve-with-changes, 1 approve; words 423 → 545 (×1.29, fixes to wrong statements); 9 carried into implementation.

## Goal

`journal::tally_in`, the session counts and the fold count every journal
record exactly once even when records written in the same second sit on both
sides of a generation boundary.

## Non-goals

No change to journal records, `rotate`, or the `W` line. No cursor of
generation and offset: generations shift by rename, so an offset names nothing
stable.

## Code review

- greenbelay: backend, lang:rust, unix, tui

## Behaviour

Found: `rotate` folds the oldest generation and deletes it. `W` is that
generation's newest second T. A record at T that sits in the next generation
(or the live file) is then `ts <= W`, so `load` drops it, and when its own
generation is folded `fold_text` skips it again. It is never counted: the
`R`, `K` and `D` rows undercount by the records at T.

Fix: a new roll-up line `E <ts> <hex digest>...` holds a digest (FNV-1a 64, `owner::fnv1a64` made `pub(crate)`, of
the raw record line bytes without the newline) of each record already folded at the second `ts`.
It applies only while `ts == W`. A record below `W` is already folded and skipped; a record at `W`
whose digest is in `E` is already folded and skipped (each entry used once);
a record at `W` with no digest in `E`, or above `W`, is counted. `fold_text` and `load` use the same rule, and a fold sets `E` to the digests of the records it counted at the new `W`:
replaced when `W` moved, extended when it did not. Ceiling-dropped records
never enter `E`. `E` is written in the same roll-up text as `W` (one atomic
rename), parsed into its own field (a malformed line is dropped, never
carried), rendered only when `ts == W`, and printed by no command. An older binary carries `E`
through as an unknown line and moves `W`, so `E` goes stale and is ignored
(its `ts != W`). `E` holds at most 256 digests (about 4.4 KB); a second with more keeps the
first 256 and the rest at that second may count twice (none seen in practice).
Two byte-identical record lines in one second across a boundary share a digest
and may still be counted once; this is the accepted residue.

## Phases

- [x] Phase 1: `journal::Row` gets `digest` (`crates/greenbelay-guard/src/journal.rs`); `Rollup` gets the `E` line (parse, render, a shared `folded` rule) used by `fold_text` and `load`, with tests (`crates/greenbelay-guard/src/rollup.rs`); the test row builder in `crates/greenbelay-guard/src/flagged_sessions.rs` gains the field.

`T` is unchanged: `cover_sessions` and `session_counts_start` keep using the
day after `W`, so session counts for `W`'s own day stay outside `T`.

## Verification

`cargo test -p greenbelay-guard` passes, including: a test with two
records in one second, one in each of two generations, folds the first and
counts the second in `tally_in` (this test fails on main); folding the second
generation counts it once; refolding the first is a no-op; a stale `E` (older
binary moved `W`) is ignored; `E` survives a render/parse round trip; a malformed `E` is dropped; a re-fold
at the same `W` extends `E`; a crash after the roll-up rename and before the
generation delete counts each record once. Clippy
`-D warnings` and `cargo fmt --check` clean.

## Full reviews (reference)

backend: approve-with-changes, then Delta approve-with-changes (cap test, lows). lang:rust: approve-with-changes, then Delta approve-with-changes (digest source, tests). unix: approve-with-changes (atomic E with W). tui: approve.

Carried into implementation: the digest is computed once in the journal parser from the raw line and used by `load` and `fold_text` with no re-hash; tests for two identical lines at `W`, for 257/300 records at `W` (cap, first 256 in journal order), and for a re-fold leaving `E` unchanged; measure the largest same-second count in the real journal.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=9b2ec4d5399c -->
