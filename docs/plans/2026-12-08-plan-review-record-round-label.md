---
status: done
branch: prog/follow-ups/t29-plan-review-round-label
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t29-plan-review-round-label
plan-id: p-01M9BB91F8DX5FYDQ61NDNB8E3
---
# Plan review record names rounds truthfully

## Review panel
👉 **Decide:** none (programme ticket; the map's approval covers it).
📍 greenbelay · 1 phase · next: implement. Panel: backend, rust, tui, unix (sonnet-5-5), codex.
**Changed by review:** pilot made able to fail; wording and listed form fixed; tests widened.
**Verdicts:** backend, tui approve; rust, unix, codex approve-with-changes; 4 carried into implementation; words 491 → 582 (×1.19); remove 0, merge 0.
📄 Full reviews: [sidecar](2026-12-08-plan-review-record-round-label.reviews.md)

## Picture
```
bodies of one plan:   A (whole panel)   B (delta)   C (backend re-run)
ledger `round`:       1                 2           3        (unchanged)

status line, one call writing 6 rows on B and 1 on C:
today:  wrote 7 rows (round 3, plan C)
after:  wrote 7 rows (round 2: 6; body 3 after round 2: 1; last plan C)
```

Only the printed words change; the ledger number stays.

## Goal
`greenbelay plan-review record` never prints a "round 3", which the
`plan-review` skill says does not exist, and its status line says which rows
belong to which round.

## Cause
`record_locked` sets `round` to the reviewed body's position among the plan
id's bodies, so a backend re-run after round 2 gets 3. The status line names
only the last written row's number: t20's one call wrote six `round: 2` rows
and one third-body row, and read as "round 3" for all seven.

## Non-goals
- No ledger change and no rewrite of old rows: `round` stays the body's
  position (`plan_time.rs` reads only `round == 1`), as do `plan_apply.rs`'s
  never-printed merge rows.
- No change to `implementation-review record`.
- No guess at which kind of re-run a later body was, since the transcript does
  not say; so body 2 is always `round 2`.

## Code review
- greenbelay: backend, lang:rust (unix, tui left out: only the wording of `record`'s stderr messages changes; exit codes and streams do not)

## Phases

- Label the bodies, one PR:
  - `crates/greenbelay-process/src/review_outcomes.rs`: one function gives a
    body's label: `round 1`, `round 2`, and from 3 on `body N after round 2`.
    The `wrote`, `already recorded`, `no rows written` and
    `body of … not saved` lines use it; that last one is reworded to
    `plan text of <label> not saved` (never `body of body 3`), and its existing
    assertion follows. When one call writes rows of more than
    one label, `wrote` lists each with its row count, in body order:
    `wrote N rows (<label>: n; <label>: n; last plan <sha12>)`, the sha being
    that of the highest body written. With one label the
    line reads as today.
  - `tests/review_outcomes.rs`: a new test with two seats on body A, the same
    two on body B and backend alone on body C, recorded in one call and again
    after a further re-run on a new body D: the first output names
    `body 3 after round 2`, the second `body 4 after round 2`, neither says
    `round 3`, and the rows keep `round` 1, 2, 3, 4. The not-saved and
    `already recorded` lines are asserted for a body past 2, and a second case
    with one plan id, recorded once per body, gets the same labels. The
    existing two-body assertion takes the listed form.
  - `docs/plan-review.md`: what the ledger `round` is, and the status line.
  - `CHANGELOG.md`: a `patch:` note under `## Unreleased`.
  - Follow-up outside this repository: the `plan-review` skill quotes only the
    one-label line; file it in the inbox.

## Verification
- The new test fails before the change (it reads `round 3`) and passes after.
- `cargo test` for the repository passes (the commit gate).
- Piloted run on the t28 transcript, each binary with its own empty scratch
  journal directory, and a stub file with no `plan-id` at the plan's original
  path (`greenbelay-wt-t28/docs/plans/…`, removed afterwards): the installed
  binary prints `round 3`; the built one prints
  `round 1: 4; round 2: 4; body 3 after round 2: 1` and no `round 3`.

## Decision log
- 2026-12-08 — programme ticket: no ExitPlanMode; the map's approval covers it.
- 2026-12-08 — the four carried points are built: tests for each, and `last plan` follows the last written row's plan id.

## Outcome
Observed 2026-12-08.
- New and changed tests on the old source → fail → 8 failed, 33 passed (`wrote 5 rows (round 3, …)`).
- The same tests with the change → pass → 41 passed.
- Repository checks (relais run-66222c82d604c-1222d) → pass → accepted.
- Pilot, installed 6.27.1 → says round 3 → `wrote 9 rows (round 3, plan 1146d37bc9cb)`.
- Pilot, built binary → no round 3 → `wrote 9 rows (round 1: 4; round 2: 4; body 3 after round 2: 1; last plan 1146d37bc9cb)`; both exit 0.
- After the review fixes, same tests → pass → 41 passed; commit gate 28 checks passed.
- Both pilot ledgers → same rows → 9 and 9, identical apart from `recorded_at`; the stub's directories removed.

## Implementation review
- implementation-review: approve on Delta; blocking output parameter and low cross-plan counts fixed. opus; 47k/57 s, 31k/36 s.
- code-review-backend: approve-with-changes; counts documented. sonnet; 61k/72 s, 20k/31 s.
- deliberate: three tests still read the expected sha from the ledger row; they check line and row agree, `plan-sha` assertions cover independence.
- code-review-language (rust): approve; counts comment added. deliberate: `place()` clones stay, a cold path. sonnet; 54k/52 s.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix,codex body-sha=1161a8d0ee39 -->
