---
status: approved
branch: prog/follow-ups/f298-greenbelay-push-review-from-own-plan-only
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/f298-greenbelay-push-review-from-own-plan-only
plan-id: p-01MAAGVB2JEY2H8M8RMTT6VBCB
---
# Push code-review requirements come from the branch's own plan

## Review panel

👉 **Decide:** none — approve if narrowing to the branch's own plan, with a note, is the whole fix.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** narrowing runs inside `declaration_of` on the text at the commit; skipped plans are journalled; tests widened.
**Verdicts:** r1 4 approve-with-changes; final 2 approve, 1 approve, 1 approve-with-changes; 3 carried; words 187 → 351 (×1.88, fixes to wrong or unverifiable statements).

## Goal

The push check (`ProfileGate::declaration_of`) adds the `## Code review`
profiles of every plan the branch changes, so a one-line front-matter rename in
an unrelated plan owes that plan's reviews (f194, decisions#710). Take the
requirements from the branch's own plan only: the changed plan whose front
matter `branch:` equals the pushed branch. When no changed plan names the
branch, every changed plan still counts, as today (a branch with no plan of its
own keeps its present check).

## Phases

- Phase 1 — `crates/greenbelay-process/src/implementation_review.rs`.
  `declaration_of` reads every plan's text at `commit` first (`git show`), then
  narrows to the plans whose front-matter `branch:` equals the branch name from
  `self.dst` (`strip_prefix("refs/heads/")`). `branch:` is read with
  `plans::split_front_matter` and `plans::field`, trimmed, one pair of quotes
  removed. A `dst` without that prefix, or no match, keeps all plans; every plan
  naming the branch counts. A plan deleted on the branch is skipped as today.
  The skipped plans journal one `note("push-plans-narrowed", ...)` naming them,
  on the `Canonical::Follow` path only (not `declaration_at`); it is the only new
  output. `provenance::Push.plans` keeps every changed plan, unchanged.
  Accepted trade-off: a branch can name itself in a plan with no section.
  Also `CHANGELOG.md` (a carried digest from before this change fails to match
  once); one PR.

## Verification

Unit tests, each failing on main: a branch changing its own plan (`branch:` =
dst, no section for the repo) and an unrelated plan declaring `backend` requires
no profile; own plan with a profile plus an unrelated one with another requires
only the own; with no plan naming the branch, the unrelated plan's profile is
still required; the same narrowing through `declaration_at`, with no note journalled; a skipped pointer plan does
not return `None`; a quoted `branch:`; a non-`refs/heads/` dst keeps all plans;
two plans naming the branch both count; a plan deleted on the branch is skipped and does not widen the set; the note appears on the push path only.
`cargo test -p greenbelay-process implementation_review`, `cargo fmt --check`,
`cargo clippy --all-targets`.

## Code review

- greenbelay: backend, lang:rust, unix, tui

## Full reviews (reference)

Round 1: backend, lang:rust, tui, unix approve-with-changes (applied). Round 2: backend and lang:rust found a corrupted body (fixed). Final binds: lang:rust, tui, unix approve; backend approve-with-changes.
Carried into implementation: a padded `branch:` test and an empty/absent `branch:` test; the note's text is plain paths, comma-separated.

<!-- panel: repos=greenbelay -->
