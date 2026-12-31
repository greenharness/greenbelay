---
status: done
branch: prog/follow-ups/f479-greenbelay-record-refusal-test-prefix
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/f479-greenbelay-record-refusal-test-prefix
plan-id: p-01MB68RP0ZMWDZEAJ5YEP2CDS4
---
# The record refusal test asserts the whole message

## Review panel
📍 greenbelay · 1 phase · 280 words · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-6), round 1 and 2; codex: approve.
**Verdicts:** 3 approve, 1 approve-with-changes; 1 carried (Picture bracket); words 254 → 280 (×1.10).
👉 **Decide:** none — approve if one exact-equality assertion is enough.
**Changed by review:** the Verification mutation, the literal expected line, the Goal's claim.

## Picture

```
record refusal:  finding 1: "nope\nx" is not ... one of `backend`, `unix`
before (contains)            └──────── checked ────────┘       ^ unchecked
after  (equals)  └──────────────── whole stderr line ───────────────────┘
```

The new assertion covers the second role and everything around the list.

## Goal
A change anywhere in the line `plan-review record` prints for an unknown role
(prefix, `finding N:`, wording, role list as built from the launches, anything
appended) fails a test. `resolve_role`'s unit test already pins its own string.

## Non-goals
No change to the refusal itself or to any code outside the one test. `record`'s
refusal has no remedy sentence (`plan-apply` adds one); none is added.

## Code review
- greenbelay: lang:rust

## Behaviour
No observable change. In `tests/plan_apply.rs`, the test
`record_with_one_bad_role_writes_nothing_and_refuses_on_one_line` today asserts
`contains("… one of `backend`")`, which stops before `unix`. It asserts instead
that stderr equals the whole line:

    greenbelay: finding 1: "nope\nx" is not a reviewer of this plan; one of `backend`, `unix`

written as that literal plus the trailing newline, and keeps its other assertions
(exit 1, empty stdout, no ledger row). The launches stay `unix, backend, unix`,
so the equality also covers sorting and dedup.

## Phases
- [x] Phase 1 — assert the full refusal line: `tests/plan_apply.rs`

## Decision log
- 2026-12-31 — Exact equality, not a longer `contains`, so added or removed text
  fails too (ticket f479).

## Verification
- Phase 1: run the one test → it passes on the current code. On a throwaway edit,
  change `resolve_role`'s list separator from `", "` to `" or "` → the old
  `contains` assertion still passes and the new equality fails.

Observed 2026-12-31:
- current code: `record_with_one_bad_role` → 1 passed, 0 failed.
- separator `" or "`: new equality fails (stderr "one of `backend` or `unix`", exit 101);
  the old `contains` test passes. Production file restored; only the test is changed.

## Implementation review
- implementation-review: approve-with-changes; both findings (observed results, tick and done) fixed here; 83k, 31 s.
- lang:rust: approve, no findings; 35k, 11 s.

## Outcome
The test asserts the whole stderr line. No production change.

## Full reviews (reference)
- backend: round 1 approve-with-changes (mutation high, literal low), 45k, 70 s; round 2 approve-with-changes (Picture bracket low), 29k, 27 s.
- lang:rust: approve-with-changes (mutation, Goal, prefix), 52k, 94 s; round 2 approve, 22k, 16 s.
- tui: approve-with-changes (mutation), 39k, 31 s; round 2 approve, 24k, 19 s.
- unix: approve-with-changes (mutation, literal), 40k, 42 s; round 2 approve, 27k, 20 s.
- codex: approve, no findings.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,tui,unix body-sha=e9bd835637bd -->
