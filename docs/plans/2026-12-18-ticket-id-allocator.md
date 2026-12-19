---
canonical: relais:docs/plans/2026-12-18-ticket-id-allocator.md
canonical-plan-id: p-01MA54D2KF12BSY4PBBCY53Q9W
phases: [0]
status: done
branch: feat/reservation-ref-push
repos: [greenbelay]
adrs: [ADR-0116]
---
# Ticket-id allocator: greenbelay's slice

The canonical plan (relais) reserves each ticket id with a create-only push of a
parentless empty-tree commit to `refs/programmes/ids/<slug>/<pair>`. Phase 0's
probe found greenbelay's push guard refusing any destination that is neither a
branch nor a tag (`crates/greenbelay-guard/src/push_target.rs`). The person chose
"greenbelay first" (canonical plan, Decision log, 2026-12-18): this branch adds
`Kind::Reservation`, so such a push owes no implementation review, preview or
browser check, while any other non-branch, non-tag destination stays unresolvable.

The branch's first commit refreshes the vendored fleet pack
(`.adr/packs/decisions.pack`), as worktree-task's Start does for every branch
(`guidance.generated-block-rides-the-change`); it changes no greenbelay code.

## Verification

Observed 2026-12-19 on `17bc40c8`:

- `cargo test -p greenbelay-guard --lib push_target::tests::a_` → `a_parentless_empty_tree_under_the_ids_namespace_is_a_reservation ... ok`, `a_branch_beside_a_reservation_resolves_to_both_kinds ... ok`, `a_reservation_lookalike_or_another_namespace_stays_unresolvable ... ok`; `test result: ok. 9 passed; 0 failed`.
- `cargo test -p greenbelay-process --lib implementation_review::tests::a_reservation` → `a_reservation_push_owes_no_review_and_a_mixed_push_is_judged_on_its_branch ... ok`; `test result: ok. 1 passed; 0 failed`.
- `cargo clippy -p greenbelay-guard -p greenbelay-process --all-targets -- -D warnings` → exit 0 on `17bc40c8`; `cargo fmt --check` → exit 0.
- Not verified here: the live create-only push through greengate's pre-push hook. That is the canonical plan's Phase 0 probe, run after this release.

## Implementation review

- implementation-review (opus): approve-with-changes, then Delta approve. Fixed: mixed-push assertion now rejects Unreadable, a [Branch, Reservation] resolve test, observed Verification, pack note. 71k+24k, 53 s+189 s.

## Code review

- greenbelay: none — not in the canonical plan's `## Code review` (added by its Decision log); implementation-review only
