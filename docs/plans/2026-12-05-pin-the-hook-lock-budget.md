---
status: active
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

- [ ] Phase 1 — the override and the pinned test: `crates/greenbelay-process/src/review_outcomes.rs`, `tests/review_outcomes.rs`, `CHANGELOG.md`, and the ticket's Resolution in `docs/programmes/follow-ups/t14-review-outcomes-lock-budget-flake.md`

## Decision log

- 2026-12-05 — pin the budget in the test rather than widen the 2500 ms
  ceiling, because a wider ceiling only moves the load at which it fails,
  and t05 settled the same class of flake this way.

## Verification

- Phase 1: build the test binary, then raise the host's load to about 40
  with `for i in $(seq 25); do timeout 120 sh -c 'while :; do :; done' & done` (host near 15 already; `uptime` read before the runs), and run the lock-budget
  test 5 times; one run of the unchanged test from `origin/main` under the
  same load gives the before number → passes each time, each `took`
  recorded, well under 2 s → <result>
- Phase 1: run the built binary's hook on a held lock with `GREENBELAY_HOOK_LOCK_BUDGET_MS=abc` → waits about 2 s and journals one `skipped` → <result>
- Phase 1: `cargo test --workspace --locked` at the commit gate → passes →
  <result>

## Outcome

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=4b1bdb8ec0a1 -->
