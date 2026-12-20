---
status: approved
branch: prog/follow-ups/f296-greenbelay-plan-review-role-low-findings
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/f296-greenbelay-plan-review-role-low-findings
plan-id: p-01MAA7XY513KE6DAPD1N5S73VZ
---
# `plan-apply` role refusals: the four low findings from greenbelay#448

## Review panel

👉 **Decide:** none — approve if four small fixes in one PR are enough.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5).
**Changed by review:** goal 3 names the asserted exit, stdout and stderr; goal 2 keeps launch order; callers named.
**Verdicts:** 2 approve, 2 approve-with-changes in round 2; 2 carried; words 155 → 211.

## Goal

Fix or rule out each finding carried from greenbelay#448 (f49):

1. `resolve_role` is `pub` where `pub(crate)` does: make it `pub(crate)`; its callers
   (`plan_apply.rs`, `review_outcomes.rs`) are in `greenbelay-process`.
2. The role list is sorted twice: `gather` sorts and dedups `known`, then
   `resolve_role` sorts its own copy. `resolve_role` keeps its sort (it makes
   the accepted list deterministic for every caller); `gather` stops sorting but keeps `known` in launch order.
   Its own "no completed review" refusal sorts through one helper instead.
3. `plan-apply`'s refusal has no CLI test: add two, an unknown role and a role
   with no completed review of the body. Each asserts exit 1 (`Fail::Io`,
   unchanged), empty stdout, one stderr line and the text: a sorted backticked
   role list, without repeats, for roles launched out of order with a repeat.
4. That refusal's list of completed roles lacks backticks: add them.

## Phases

- Phase 1 — `crates/greenbelay-process/src/plan_review.rs` (`pub(crate)`),
  `crates/greenbelay-process/src/plan_apply.rs` (no sort in `gather`; the
  `completed_roles` helper, backticked), `tests/plan_apply.rs` (two CLI
  tests), `CHANGELOG.md`; one PR.

## Verification

The two CLI tests above; `resolve_role`'s unit tests guard the accepted list's
order. `cargo test --test plan_apply`, `cargo fmt --check`, `cargo clippy --all-targets`.

## Code review

- greenbelay: backend, lang:rust, unix, tui


## Full reviews (reference)

Round 1: backend, tui, unix approve-with-changes; lang:rust approve. Round 2: backend approve-with-changes (carried: concrete `b, a, b` example); tui, unix, lang:rust approve.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=cd11138fcce0 -->
