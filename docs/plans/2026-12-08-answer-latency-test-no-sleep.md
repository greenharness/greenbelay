---
status: active
branch: prog/follow-ups/t28-answer-latency-test-timing
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t28-answer-latency-test-timing
plan-id: p-01M9B5SCHKMMBQJ1D2ZDQRGRER
---
# Answer latency test without sleep

## Review panel
👉 **Decide:** none (programme ticket; the map's approval covers it).
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, rust, tui, unix (sonnet-5-5), codex.
**Changed by review:** bounds derived from clock readings, not fixed; ask-time mutation added; journal value recorded.
**Verdicts:** backend approve-with-changes on the final body; codex high applied; 3 carried; remove 0, merge 0.
📄 Full reviews: [sidecar](2026-12-08-answer-latency-test-no-sleep.reviews.md)

## Picture
```
today:  Pre writes t0 --sleep 1.1s--spawn--> Post: secs in 1..=3
        a spawn delayed 2.9 s gives 4 -> the test fails
after:  Pre writes t0; the test rewrites it to t0 - 3600 s --> Post
        bracket Post with before_ms/after_ms; derive expected seconds
        from those readings and the rewritten timestamp; duration_ms gives 4
```

The measured latency stays the hook's own; only the start time moves back.

## Goal
A slow host can no longer fail
`the_answer_latency_is_measured_not_read_from_duration_ms`, and the test
still fails when the latency is read from `duration_ms`.

## Non-goals
- No change to the hook or to `latency()`; no clock override.
- Other timing in `tests/preview.rs`.

## Code review
- greenbelay: backend, lang:rust (unix, tui left out: no command, flag or output change)

## Behaviour
Today the test sleeps 1.1 s and expects 1 to 3 whole seconds, so the sleep
plus one hook spawn must take under 4 s.

After: between the two hook calls the test reads the ask record the
PreToolUse hook wrote (`previews/asks/q1` under the test's data directory),
checks it has five tab-separated fields and that the fifth, the ask time in
milliseconds, lies between the test's own clock before and after that hook
call, then rewrites the fifth field one hour earlier, retaining that value
as `asked_ms`. Immediately before and after the synchronous PostToolUse
call, capture `before_ms` and `after_ms` using SystemTime since UNIX_EPOCH,
truncated to milliseconds just like production. Expect seconds in the
inclusive range `(before_ms - asked_ms) / 1000` through
`(after_ms - asked_ms) / 1000`, and `dur=4200ms`. Assert the timestamp
ordering before subtracting. This assumes the wall clock does not step
back during the test; scheduling delays enlarge the observed bracket
instead of crossing a fixed deadline. No sleep remains.

## Phases
- [ ] Phase 1: rewrite that one test as above in `tests/preview.rs`, and
  close the ticket in
  `docs/programmes/follow-ups/t28-answer-latency-test-timing.md` with its
  Resolution and `gist:` line.

## Decision log
- 2026-12-08 — backdate the record rather than add a clock override to the
  hook, because a test needs no production switch.

## Verification
- Phase 1: `cargo test --test preview the_answer_latency_is_measured_not_read_from_duration_ms`
  → 1 test run; the journal line reads `by option,<secs>s,dur=4200ms`,
  with seconds inside the derived PostToolUse bracket (record asked_ms,
  before_ms, after_ms, both derived bounds and the journalled value)
  → (to record)
- Phase 1: search that test function for `sleep` → no match → (to record)
- Phase 1: `cargo test --test preview` → no failure in the rest of the file →
  (to record)
- Phase 1: make `latency()` take its seconds from `duration_ms` → the test
  fails on the range (4) → (to record); revert.
- Phase 1: temporarily backdate the ask by an additional 600 s, retaining
  the actual rewritten timestamp for the derived bounds → the journalled
  seconds satisfy the adjusted bracket without any real wait →
  (to record); revert.
- Phase 1: make `on_pre_ask` write `now_ms() - 60_000` → the test fails on the
  ask-time bracket → (to record); revert.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix,codex body-sha=1146d37bc9cb -->
