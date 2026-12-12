+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# push-preview names the cause when a prog/ plan's ticket is rejected

## Question

[t33](t33-push-preview-names-missing-ticket-plan.md) gave a
`prog/<slug>/<id>` push with no plan naming `ticket:` the plan remedy. A push
whose plan does name a `ticket:` that the programme pass rejects (the ticket
is closed, the map is `proposed`, or its `repos` omits the repository) still
gets the person-approval remedy, which a drive cannot follow. What should
`push-preview` print for each rejection, so a drive sees only the cause-specific
fix?

## Look at

- `crates/greenbelay-process/src/push_preview.rs`: `examine` and the
  `ticket-plan-missing` branch t33 added.
- The programme pass that rejects the ticket, for the three causes it names.
- `tests/preview.rs`: the t33 cases.

## Answer looks like

A merged PR in which a `prog/` push whose plan names a rejected ticket prints
the remedy for that cause, never the person-approval one, with a test for
each of the three causes.

## Resolution

gist: a `prog/` push whose plan names a ticket the pass rejects prints that cause's own fix, never the person-approval one.

- Three causes carry a drive fix: ticket not `open` (`HELD ticket closed`), map `status` neither approved nor standing (`HELD map not approved`), ticket `repos` omitting the repository (add it). Each journals `ticket-rejected <branch> <closed|map-unapproved|repos-omits>`.
- Any other rejection, and any non-`prog/` branch, keeps today's text.
- Plan: `docs/plans/2026-12-12-push-preview-rejected-ticket-plan.md`; tests: four `*drive*` cases in `tests/preview.rs`.
