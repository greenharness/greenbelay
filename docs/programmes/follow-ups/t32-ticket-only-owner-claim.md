+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Ticket-only owner claim, and the programme-claim observer retired

## Question

relais f41 (relais #785, merged 2026-12-09) makes `relais programme claim`
run `greenbelay owner claim --ticket <repo>/<slug>/<id>` itself. That leaves
two things in greenbelay:

1. The `observe_programme_claim` observer in `src/hook.rs` is marked
   `holds-until` that change. Delete it once a relais release that carries
   #785 is installed here. Until then, deleting it would leave claims from
   the older relais unrecorded.
2. `owner claim --ticket` also takes the caller's worktree, so a driver that
   claims from the main checkout takes that checkout in greenbelay's store.
   Should greenbelay offer a ticket-only claim (no worktree) for this caller?

## Look at

- `src/hook.rs`, `observe_programme_claim` and its `holds-until` comment
- `rules::work_owner::programme_claims` and its tests
- the `owner claim` command and `greenbelay_guard::owner`
- relais `docs/programmes/follow-ups/f41-claim-calls-owner-claim.md`,
  Resolution

## Answer looks like

A merged change: the observer and its parser are gone, or kept with the
reason why. `owner claim --ticket` from a main checkout records the ticket
without taking the checkout, or the Resolution explains why it should. Check
first that `relais --version` shows a release that carries #785.
