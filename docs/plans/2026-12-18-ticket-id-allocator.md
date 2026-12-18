---
canonical: relais:docs/plans/2026-12-18-ticket-id-allocator.md
canonical-plan-id: p-01MA54D2KF12BSY4PBBCY53Q9W
phases: [0]
status: active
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

## Verification

- `cargo test -p greenbelay-guard --lib push_target`: the reservation and the
  lookalike tests pass (a real commit, a non-root empty tree, `refs/notes/x`,
  `refs/relais/ids/x` stay unresolvable).
- `cargo test -p greenbelay-process --lib implementation_review`: a
  reservation-only push is declined `no-branch`; a mixed push is judged on its branch.
- clippy `-D warnings` and `cargo fmt --check` clean.

## Code review

- greenbelay: none — not in the canonical plan's `## Code review` (added by its Decision log); implementation-review only
