---
status: done
branch: prog/follow-ups/t52-fixed-rows-in-reports
repos: [greenbelay]
ticket: greenbelay:follow-ups/t52-fixed-rows-in-reports
plan-id: p-01M9TJ0W27MZVYVM1FSQHWZRFD
---
# Count fixed rows in the report and the beacon

## Review panel

👉 **Decide:** none — approve if counting fix rows in `rollup` and mapping `fixed` to a `warn` beacon, with no schema change, is the whole fix.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, lang:rust, unix, tui (sonnet-5-5).
**Changed by review:** the raw-journal gate in `build` named; the `firings` and rate step documented; a text pointer line and JSON-only split.
**Verdicts:** 4 approve-with-changes; words 327 → 501 (×1.53, fixes to wrong statements); 6 carried into implementation.

## Goal

#503 journals `fixed`, `would-fix`, `fix-dropped` and `fix-failed`; only
`greenbelay status` counts them. `Bucket::of` is `None` for them, so a rule
moved to stance `fix` shows zero firings in the weekly report
(`rollup::Buckets::add`, `build`) and sends no `harness.fire` beacon. The
14-day success and rollback measures of
`docs/plans/2026-12-13-hooks-fix-the-command.md` need those readers before any
default moves to `fix`.

## Readers audited

- Drop the rows, fixed here: the weekly report (`rollup::build`, `Buckets`,
  `RuleReport`, `to_json`, `to_text`) and `beacon::fire`.
- Already right: `Seen::count` (`greenbelay status`) and the roll-up fold
  (`fold_text` keeps the rows).
- Do not read journal outcomes, no change: `graduate` (reads the corpus and
  stance caps), `compliance` (reads transcripts and shapes).
- `counts_for_session` (session notice) stays denied/advised only: a fixed call
  needs no notice.

## Phases

- [x] Phase 1: one PR.

1. Report, in `crates/greenbelay-guard/src/rollup.rs`: `RuleReport` gains `fixed`, `would_fix`, `fix_dropped`, `fix_failed`.
   `Buckets` gains the same four counters and `Buckets::add` falls through to `FixNote::of` in its `None` arm; the journal-row gate in `build` also admits `FixNote::of(..).is_some()`, as the fold does (else raw, unfolded rows stay zero). `firings()` adds `fixed` and `fix_dropped`, the two that are a firing's only
   record (as `Seen::total` does); `would_fix` and `fix_failed` sit beside a
   firing's own record and are not added. `to_json` gains the four fields
   (keys always emitted, 0 when none; additive). `firings` and the derived `rate/1000` now include the two, so a week-over-week series for a rule at stance `fix` steps; `docs/measuring.md` says so and the PR names the `rollup --json` consumers. The text table keeps its columns (80-column rows); when any week has a fix row it ends with one line pointing to `greenbelay rollup --json` for the split.
2. Beacon, in `crates/greenbelay-guard/src/beacon.rs`: `fire` takes its verdict from `Bucket::of`, else a `Verdict::of_record` fallback on `FixNote` (no new `Bucket` variant: it would widen `Seen::count`, `Buckets` and the fold). `fixed` and `fix-dropped` emit a `harness.fire` with verdict `warn`
   (the rule spoke and the call went on, or was refused by another rule).
   `would-fix` and `fix-failed` emit nothing (beside a firing that already emits).
   **No schema change**: the verdict enum `pass|warn|block` is the receiver's
   contract and stays; the doc in `docs/configuration.md` says `fixed` and `fix-dropped` read as `warn`, so `warn` mixes advised and fixed calls: fix-specific measures read the report's fields, not the beacon. A call fixed then refused by another rule gives two beacons (`warn` and that rule's `block`).
3. `docs/measuring.md` and `docs/configuration.md`: say the report counts them.

Rollback: revert the PR.

## Verification

- Tests, in `rollup.rs` and `tests/beacons.rs`: one test over folded rollup rows and raw journal rows together, each with one of denied, fixed, would-fix, fix-dropped, fix-failed, build a report with `firings` = fixed + fix_dropped and the four JSON fields; the
  beacon test lists `fixed`/`fix-dropped` as `warn` and the two notes as none.
- `rollup --json` with fix rows: stdout parses as JSON, stderr carries no new output (the existing no-transcripts warning is expected).
- `cargo test -p greenbelay-guard` and `--test beacons`.

## Code review

- greenbelay: backend, lang:rust, unix, tui

## Outcome

Observed before the push: the built binary on a scratch `CLAUDE_CONFIG_DIR` journal of 3 fixed, 1 denied, 1 fix-dropped, 1 would-fix, 1 fix-failed: `rollup --json` stdout parses with fixed 3, would_fix 1, fix_dropped 1, fix_failed 1, firings 5 (stderr only the existing no-transcripts warning), and the text table ends with the pointer line. `cargo test -p greenbelay-guard --lib` and `cargo test --test beacons` pass. The new rollup test feeds folded rows (denied, fixed, would-fix, fix-dropped, fix-failed) plus raw journal rows of the four fix outcomes and gets fixed=2, would_fix=2, fix_dropped=2, fix_failed=2, firings=5, the text pointer line, and the JSON keys. The beacon table gains `fixed` and `fix-dropped` as `warn` and `would-fix` and `fix-failed` as no beacon.

## Decision log

- Beacon schema: no change; the `pass|warn|block` enum is the receiver's contract, so `fixed` reads as `warn`. A `fix` verdict would be a receiver change (blue-factory) and is not made here.
- The text table keeps its columns; one pointer line to `rollup --json` when a week has a fix row.
- Carried: a post-release check that one `fixed` call yields one `warn` beacon at the receiver; the `retro` reader of `greenbelay-rollup-v1` sees `firings` step for rules at `fix`.

## Implementation review

- implementation-review: round 1 approve-with-changes (blocking wildcard arm in `of_record`, CLI check, plan path), all fixed; delta approve-with-changes (low: stderr wording), fixed.
- backend: round 1 approve-with-changes (low: JSON-only assertion added; rate and beacon dedup deliberate: same as other buckets); delta approve.
- lang:rust: round 1 approve-with-changes (exhaustive match fixed; second classifier, per-field docs, u64 sum deliberate); delta approve.
- unix: round 1 approve; delta approve. tui: round 1 approve-with-changes (footer wording fixed; footer for note-only rows and no row marker deliberate); delta approve.

## Full reviews (reference)

- backend: approve-with-changes (beacon `warn` mixes advised and fixed; text split; verification; round 2 carried: observable rate check, name consumers, post-release beacon check, left-out profiles).
- lang:rust: approve-with-changes (high: the raw-journal gate at the `build` loop; fire verdict fallback; tests for both paths).
- tui: approve-with-changes (text table pointer line; `firings` series step).
- unix: approve-with-changes (key always emitted; rate step; JSON stdout test).
- Consumers of `rollup --json`: the repository's `retro` reader of `greenbelay-rollup-v1` (docs/measuring.md); no code in this repository reads `firings`.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,unix,tui body-sha=0063042755db -->
