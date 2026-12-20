---
status: approved
branch: prog/follow-ups/f296-greenbelay-plan-review-role-low-findings
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/f296-greenbelay-plan-review-role-low-findings
---
# `plan-apply` role refusals: the four low findings from greenbelay#448

## Goal

Fix or rule out each finding carried from greenbelay#448 (f49):

1. `resolve_role` is `pub` where `pub(crate)` does: make it `pub(crate)`.
2. The role list is sorted twice: `gather` sorts and dedups `known`, then
   `resolve_role` sorts its own copy. `resolve_role` keeps its sort (it makes
   the accepted list deterministic for every caller); `gather` stops sorting.
   Its own "no completed review" refusal sorts through one helper instead.
3. `plan-apply`'s refusal has no CLI test: add two, an unknown role and a role
   with no completed review of the body.
4. That refusal's list of completed roles lacks backticks: add them.

## Steps

1. `plan_review.rs`: `pub(crate) fn resolve_role`.
2. `plan_apply.rs`: drop the sort in `gather`; `completed_roles` sorts, dedups
   and backticks the list for the "no completed" message.
3. `tests/plan_apply.rs`: the two CLI tests. Changelog entry under Unreleased.

## Verification

`cargo test --test plan_apply`, `cargo fmt --check`, `cargo clippy --all-targets`.

## Code review

- backend
