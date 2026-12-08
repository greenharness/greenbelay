---
status: done
branch: prog/follow-ups/t26-preview-register-test-flake
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t26-preview-register-test-flake
plan-id: p-01M9AYZYZDCJA642ZMT45DWAJP
---
# Preview page written in the first millisecond

## Review panel
👉 **Decide:** none (programme ticket; the map's approval covers it).
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, rust, unix, tui (sonnet-5-5), codex.
**Changed by review:** verify the fix with the old test; pin unit boundaries; writable handle on Windows.
**Verdicts:** 4 approve after round 2, codex approve; 0 carried; words 432 → 540 (×1.25).
📄 Full reviews: [sidecar](2026-12-08-preview-page-written-first-millisecond.reviews.md)

## Picture
```
page mtime 12.000181s            call starts 12.020s
        |---------------------------|
today:  ms part is 0 -> "whole seconds" -> 12 < 12 ? no -> BOUND
after:  written_before: nanos != 0 -> ms -> 12000 < 12020 -> refused
```

The page is older than the call in both rows; only the new comparison sees it.

## Goal
`preview register` binding refuses a page rendered before the call, also
when that page was written in the first millisecond of a second. The test
that guards this no longer depends on a sleep.

## Non-goals
- Filesystems with other coarse granularities (2 s, 10 ms): unchanged.
- The other fixed sleep in `tests/preview.rs` (the answer-latency test), which
  waits for a real second to pass.

## Code review
- greenbelay: backend, lang:rust (unix, tui left out: no command, flag or output change)

## Behaviour
Cause, measured: `printed_by_this_call` truncates the page's mtime to
milliseconds and reads `ms % 1000 == 0` as "this filesystem keeps whole
seconds". A nanosecond filesystem hits that for 1 mtime in 1000, then only
seconds are compared, and a page from earlier in the same second binds. The
hook then says nothing. 5 of 6,000 runs of the test failed so, all five with
a page mtime under 1 ms past a second. Load is not the cause.

After: seconds are compared only when the mtime has no sub-second part at
all (`subsec_nanos() == 0`). Otherwise milliseconds, as today.

## Phases
- [x] Phase 1: in `crates/greenbelay-process/src/preview.rs`, move the
  comparison into a pure `written_before(written: Duration, started_ms: u64)`,
  keyed on `subsec_nanos()` (an unreadable or pre-epoch mtime is still refused
  at the call site; the comment on the old rule is rewritten), with unit tests for a first-millisecond mtime (12.000181 s is before a
  start of 12020 ms, not before 12000 ms), a whole-second one (12 s is not
  before 12020 ms, is before 13000 ms) and an ordinary one on each side. In `tests/preview.rs`, replace the
  20 ms sleep by setting the page's mtime 60 s back with `File::set_modified` on a handle opened with `OpenOptions::new().write(true)` (Windows refuses it on a read-only one).
  Record the fix in `CHANGELOG.md` and close
  `docs/programmes/follow-ups/t26-preview-register-test-flake.md`.

## Decision log
- 2026-12-08: the ticket blamed the 20 ms sleep and load. The failures show an
  empty hook answer and a `registered` journal line, so the production
  comparison is fixed too.
- 2026-12-08: the test states the page's age instead of waiting for the clock;
  the same-second boundary moves to the unit tests, where it is exact.

## Verification
- Unit test for a first-millisecond mtime, run against the old comparison →
  fails; against the new one → passes.
  Observed: failed at `assert!(written_before(page, 12_020))`; passes after.
- The integration test with the mtime check disabled (`written_before` returns
  false) → fails at the `NOT bound` assertion; restored → passes.
  Observed: failed at `tests/preview.rs:719`; restored, `--test preview` passes.
- The unchanged test (20 ms sleep) against the fixed comparison, before the
  test is edited, 6,000 times, 8 in parallel → 0 failures (5 before).
  Observed: 6,000 runs, 0 failures, load average 17 to 33.

## Implementation review
- implementation-review: approve, then approve on the delta; candidates both fine (opus; 65k, 45 s).
- backend: approve-with-changes (name the heuristic's limit, fixed), delta approve (sonnet; 68k, 86 s).
- lang:rust: approve, no finding (sonnet; 46k, 53 s).

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,unix,tui body-sha=a355c2284d01 -->
