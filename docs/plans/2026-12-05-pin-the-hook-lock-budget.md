---
status: done
branch: prog/follow-ups/t14-review-outcomes-lock-budget-flake
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t14-review-outcomes-lock-budget-flake
plan-id: p-01M93WF6Z77N836V3Q2CNDQJFD
---
# Pin the hook lock budget in tests

## Review panel

👉 **Decide:** none — approve if a 200 ms pin with a 2 s ceiling holds at load 40.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** pure `parse_hook_lock_budget` (no env mutation in tests); `bin()` removes the var; an `abc` fallback check.
**Verdicts:** round 1 4 approve-with-changes, round 2 4 approve; 1 carried; words 497 → 603 (×1.21); remove 0, merge 0. codex: skipped (ticket session, small plan).
📄 Full reviews: [2026-12-05-pin-the-hook-lock-budget.reviews.md](2026-12-05-pin-the-hook-lock-budget.reviews.md)

## Picture

```
 today (test, held lock)              after this plan
 -----------------------              ---------------
 hook start --> wait 2 s --> skip     hook start --> wait 200 ms --> skip
 |<------- ceiling 2500 ms ------>|   |<--------- ceiling 2000 ms ------->|
 slack 0.5 s: load 38 took 2.96 s     slack 1.8 s; shipped budget still 2 s
```

The test pins the hook's lock wait short, so process start on a loaded
host has 1.8 s of slack instead of 0.5 s.

## Goal

`a_held_ledger_lock_makes_the_hook_journal_one_skip_within_the_budget`
times the whole hook process against 2500 ms while the hook waits 2 s for
the held ledger lock: 500 ms of slack for process start, transcript reading
and journalling. At load 38 that took 2.96 s and failed the 6.13.0 release
commit. Pin the budget short in the test, as t05 pinned the Stop deadline,
so the test passes on a loaded host and the shipped 2 s budget is unchanged.

## Non-goals

- The shipped budget: `HOOK_LOCK_BUDGET` stays 2 s.
- Other timing assertions in the test suite, and the lock primitive
  (`greenbelay_guard::lock::lock_within`).

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: no output change)

## Behaviour

- The `PostToolUse` plan-review-record hook waits for the ledger lock for
  `hook_lock_budget()`: `HOOK_LOCK_BUDGET` (2 s), or
  `GREENBELAY_HOOK_LOCK_BUDGET_MS` when it parses as a `u64`, named and read as `clear_boundary::deadline()` reads its own: unset or unparsable keeps 2 s, silently.
- The harness gains `World::hook_with(cmd: Command, payload)`, and `World::hook`
  calls it with `self.bin()`; the lock-budget test sets the variable with `.env(...)` on its own `Command`, so no other test sees a 200 ms budget; `bin()` also removes it, so a host export cannot leak in.
- The lock-budget test pins the override at 200 ms and asserts the hook
  took at least 200 ms and under 2 s: under the shipped budget, so it shows
  the pinned budget bounded the wait, with 1.8 s of slack instead of 0.5 s.
- A unit test holds the parsing through a pure `parse_hook_lock_budget(Option<&str>) -> Duration`, so no test mutates the environment: unset → 2 s, `abc` → 2 s, `150` → 150 ms, `0` → 0 ms (one non-blocking attempt, then `skipped`).
- The doc comments on `HOOK_LOCK_BUDGET` and `on_plan_answered` say "the lock budget (2 s unless overridden)"; no skip text prints a literal 2 s.
- A CHANGELOG line under `## Unreleased` names the override as a test setting, in whole milliseconds, with the silent 2 s fallback.

## Phases

- [x] Phase 1 — the override and the pinned test: `crates/greenbelay-process/src/review_outcomes.rs`, `tests/review_outcomes.rs`, `CHANGELOG.md`, and the ticket's Resolution in `docs/programmes/follow-ups/t14-review-outcomes-lock-budget-flake.md`

## Decision log

- 2026-12-05 — pin the budget in the test rather than widen the 2500 ms
  ceiling, because a wider ceiling only moves the load at which it fails,
  and t05 settled the same class of flake this way.
- 2026-12-05 — implementation review: the override is clamped to 2 s
  (`.min(HOOK_LOCK_BUDGET)`), so it only shortens the wait; unit cases
  `99999` and `u64::MAX` → 2 s join the four above, because an unbounded
  value could hang the hook or overflow `Instant + budget`.

## Verification

- Phase 1: build the test binary, then raise the host's load to about 40
  with `for i in $(seq 25); do timeout 120 sh -c 'while :; do :; done' & done` (host near 15 already; `uptime` read before the runs), and run the lock-budget
  test 5 times; one run of the unchanged test from `origin/main` under the
  same load gives the before number → passes each time, each `took`
  recorded, well under 2 s → 25 loops added; 1-min load 120 then 146 (5-min 42 to 50), above the target since other sessions also ran; 5 of 5 passed, `took` 226, 224, 222, 220, 220 ms. Deviation: the `origin/main` test itself was not run; the real hook with no override (the old test's path) stands in for it, 2052 ms, under 2500 ms this time, so the original failure was not reproduced and the fix rests on 1.8 s of slack against 0.5 s
- Phase 1: run the built binary's hook on a held lock with `GREENBELAY_HOOK_LOCK_BUDGET_MS=abc` → waits about 2 s and journals one `skipped` → 2060 ms at load 15 and 2027 ms at load 146, one `skipped` each; unset: 2016 and 2052 ms; `200`: 219 ms
- Review fix: the override is clamped to 2 s; the built hook on a held lock with `18446744073709551615` → 2060 ms, `99999` → 2029 ms, `0` → 17 ms, one `skipped` each (the unclamped binary hung on the first)
- Phase 1: `cargo test --workspace --locked` at the commit gate → passes →
  the commit gate passed at `feeb3356` and at the clamp commit `683bcff6` (28 checks each, `pre-commit-cargo-test` and clippy included); the rebase onto `959ff3fc` replayed them through the same gate

## Implementation review

- implementation-review (opus): round 1 approve-with-changes, 3 findings: verification rows corrected, pack refresh deliberate (rides the branch); delta approve-with-changes, 2 low plan-text notes, fixed here. 42k+25k tokens, 42+31 s.
- backend (sonnet): approve-with-changes → approve; clamp fixed; silent fallback deliberate (matches `clear_boundary::deadline()`). 33k+15k, 16+6 s.
- lang:rust (sonnet): approve-with-changes → approve; `took=` print deliberate (plan panel's tui seat asked for it). 40k+14k, 15+5 s.
- unix (sonnet): approve-with-changes → approve; clamp fixed (u64::MAX overflowed `Instant + budget`), `0` documented. 37k+15k, 14+6 s.

## Outcome

Shipped: the hook's lock budget reads `GREENBELAY_HOOK_LOCK_BUDGET_MS`, clamped to the shipped 2 s; the lock-budget test pins 200 ms and passed 5 of 5 at load above 40 (220 to 226 ms). Not done: the original 2.96 s failure was not reproduced (the old path took 2052 ms at that load). Surprise: an unclamped huge value hung the real hook, which the review caught.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=4b1bdb8ec0a1 -->
