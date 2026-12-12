+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: the `relais programme claim` observer is deleted (relais 0.108.0, installed here, carries #785); `owner claim --ticket` from a main checkout claims the ticket alone, and claim and release name the session by `CLAUDE_CODE_SESSION_ID`.

- Plan: [2026-12-11-ticket-only-owner-claim](../../plans/2026-12-11-ticket-only-owner-claim.md).
- `relais --version` printed `relais 0.108.0`; relais `ebe14620` (#785) is in tag v0.108.0 and no earlier tag.
- Ticket-only is the main-checkout default (a `.git` that is the common dir), not a flag, so relais 0.108.0's call gets it with no relais release. A linked worktree is still claimed beside its ticket. stderr says `main checkout left as it is (ticket only)`.
- The observer recorded the payload's session; the CLI recorded the registry's, which can lag after a `/clear` (Codex, at the plan review). The CLI now takes `CLAUDE_CODE_SESSION_ID` when it is an id, keeping the registered process. While the registry lags, such a record reads `cleared`, as the observer's did: decided by the agent (ADR-0080) over a unix panel blocker, since the registry's session leaves the record `cleared` longer.
- Follow-ups: `host_session::liveness_in` could read a record whose pid and start match a registry file naming another session as live, not `cleared`, while the registry catches up after a `/clear`.
