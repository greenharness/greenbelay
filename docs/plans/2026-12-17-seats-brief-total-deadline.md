---
status: done
branch: prog/follow-ups/t68-seats-brief-total-deadline
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t68-seats-brief-total-deadline
plan-id: p-01MA2DGG0Q0GXWMKT0R701J30W
---
# plan-panel seats brief: a total deadline

## Review panel

👉 **Decide:** none — approve if one shared deadline over the existing per-command bound is enough.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, rust, tui, unix (sonnet-5-5).
**Changed by review:** Code review line written; picture shows no spawn once spent; before-figure and a past-`end` unit test added.
**Verdicts:** r1 four approve-with-changes; r2 one approve, three approve-with-changes; 9 carried into implementation; words 226 → 312 (×1.38, fixes); remove 0, merge 0.

## Picture

```
brief start --> end = now + 30 s
  each command: min(10 s, end - now)
  end spent (left = 0) --> no spawn; unavailable: <source>: total deadline exceeded
```

One `end` instant is shared by every command of the brief.

## Goal

`greenbelay plan-panel --seats --brief` ends within one total deadline (30 s, `GREENBELAY_BRIEF_TOTAL_DEADLINE_MS` in tests), however many `greentopo resolve` calls hang (before: up to 20 keys x 10 s = 200 s). Each command keeps its 10 s deadline, cut to what is left; the command in flight when the total runs out reports its own timeout, and each source reached after it is spent is the gap `unavailable: <source>: total deadline exceeded`.

## Non-goals

- No change to the per-command 10 s deadline or to any other verb.
- An unparsable `GREENBELAY_BRIEF_TOTAL_DEADLINE_MS` falls back to 30 s; it is a test knob, not in `--help`.
- No new flag or exit code: a gap stays exit 0.

## Phases

- [x] Phase 1 — In `crates/greenbelay-process/src/plan_seats.rs`, `run` takes an `end` instant fixed at the start of `brief` and cuts each command's deadline to the time left; in `tests/plan_seats.rs`, a stub that hangs on every resolve proves it.

## Verification

- A stub greentopo that sleeps on every `resolve`, total deadline 1 s: the verb exits 0 well under 8 s and each key is an `unavailable: greentopo resolve <key>:` line in stdout and stderr; the first key's gap is its own timeout, each later key reads `total deadline exceeded`.
- A unit test of `run` with an `end` already past returns `total deadline exceeded` without spawning (covers git and relevant too).
- The existing hung-greentopo test still passes.

## Code review

- greenbelay: backend, lang:rust (unix, tui, architect left out: one verb's internals, no output or contract change)

## Observed results

- Hang stub, total 1 s: exit 0; k.one is its own timeout, k.two `total deadline exceeded`; `cargo test --test plan_seats` passes.
- Past `end`: unit test returns `total deadline exceeded` with no spawn. Knob `0`: every source is a gap; a huge value is clamped to 30 s, no panic.

## Implementation review

- implementation-review: r1 approve-with-changes (phase tick, first-key assertion, `0` knob test: fixed); Delta and confirming Delta approve-with-changes, names renamed (fixed); `&mut Gaps` parameter predates the branch, `deliberate: pre-existing`.
- backend: r1 approve-with-changes, fixed; Delta approve. Orphan stub `sleep` is `run_bounded_for`'s reap, `deliberate: t30`.
- lang:rust: r1 approve-with-changes (huge knob clamped, const, rewrap: fixed); Delta approve.

## Full reviews (reference)

Carried into implementation (round 2, medium or low): name how a cut-deadline timeout reads and assert its text; test that a bad or `0` knob falls back or makes every source a gap; unit test fixes `end` with `Instant::now()` taken before the call; gap line may say `(N s budget; source not tried)`; stderr could summarise skipped sources; no progress output while waiting. All are wording or test detail, none blocks.

- backend r1 approve-with-changes (16k tokens, 17 s); r2 approve-with-changes.
- rust r1 approve-with-changes (28k, 19 s); r2 approve.
- tui r1 approve-with-changes (13k, 17 s); r2 approve-with-changes.
- unix r1 approve-with-changes (12k, 12 s); r2 approve-with-changes.

<!-- panel: repos=greenbelay reviewers=backend,language,tui,unix body-sha=35f1faa0cd0b -->
