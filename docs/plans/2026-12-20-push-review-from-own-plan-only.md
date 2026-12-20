---
status: approved
branch: prog/follow-ups/f298-greenbelay-push-review-from-own-plan-only
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/f298-greenbelay-push-review-from-own-plan-only
---
# Push code-review requirements come from the branch's own plan

## Goal

The push check (`ProfileGate::declaration_of`) adds the `## Code review`
profiles of every plan the branch changes, so a one-line front-matter rename in
an unrelated plan owes that plan's reviews (f194, decisions#710). Take the
requirements from the branch's own plan only: the changed plan whose front
matter `branch:` equals the pushed branch. When no changed plan names the
branch, every changed plan still counts, as today (a branch with no plan of its
own keeps its present check).

## Phases

- Phase 1 — `crates/greenbelay-process/src/implementation_review.rs`
  (`declaration_of` narrows `plans` to those whose `branch:` is the branch name
  from `dst`, stripped of `refs/heads/`; both the push judgement and
  `declaration_at` go through it), a unit test, `CHANGELOG.md`; one PR.

## Verification

Unit test: a branch changing its own plan (`branch:` = dst, no section for the
repo) and an unrelated plan (declares `backend`) requires no profile; with no
plan naming the branch, the unrelated plan's profile is still required.
`cargo test -p greenbelay-process implementation_review`, `cargo fmt --check`,
`cargo clippy --all-targets`.

## Code review

- greenbelay: backend, lang:rust, unix
