+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# push-preview names the missing ticket plan on a prog/ branch

## Question

On 2026-12-11 a relais drive ticket session (greenrack f22) implemented,
reviewed and committed its work on `prog/<slug>/<id>`, but never wrote its
plan file `docs/plans/<date>-<slug>.md` with `ticket: <repo>:<slug>/<id>`
front matter. The push-preview guard passes a UI push from a drive only when
the branch carries a plan naming its open ticket. Without one, it printed its
generic remedy (register a preview, ask the person a marked question, push
after approval). A drive cannot do any of those, so the session reported
`HELD push-preview guard needs a person's approval of a browser preview`.

When the pushed branch is `prog/<slug>/<id>` and no plan on it names
`ticket:`, the finding should say that, and give the fix: add
`docs/plans/<date>-<slug>.md` with `ticket: <repo>:<slug>/<id>` front matter,
then land again. It should not print the person-approval remedy for this case.

## Look at

- `crates/greenbelay-process/src/push_preview.rs`: `examine` (around line 62)
  builds the `Finding`, whose `remedy` (around line 79) is the generic
  preview text; `confirm` (around line 101) reads the finding back.
- `tests/preview.rs`: the existing push-preview cases.
- The plan-naming rule the guard already applies to a drive push, so the new
  remedy names the same `ticket:` key it checks.

## Answer looks like

A merged PR in which a `prog/<slug>/<id>` push with no plan naming `ticket:`
prints the plan remedy (add `docs/plans/<date>-<slug>.md` with
`ticket: <repo>:<slug>/<id>` and land again), not the person-approval
remedy. Tests cover two cases: a `prog/` branch with no plan, which gets the
plan remedy, and a `prog/` branch whose plan names its ticket, which does not.

## Resolution

gist: a `prog/<slug>/<id>` push with no plan naming `ticket:` now gets the plan remedy (add the plan, or fix the plan's adding commit), never the person-approval one.

`push-preview` reads the drive branch name: with no plan, the fix is to add `docs/plans/<date>-<slug>.md` with `ticket: <repo>:<slug>/<id>`. With a first plan that has no `ticket:`, the fix is to add the line in the commit that added the plan (`git commit --fixup`, then `GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash`), because the programme pass reads the plan as that commit wrote it. Then land again. The journal excerpt is `ticket-plan-missing <branch>`. Tests: no plan, a plan without `ticket:` (a later edit stays uncovered; the remedy run verbatim covers), a plan naming its ticket, a picked mockup, no map, no remote. Plan: docs/plans/2026-12-11-push-preview-names-missing-ticket-plan.md.
