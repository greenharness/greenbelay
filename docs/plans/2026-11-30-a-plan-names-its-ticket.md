---
canonical: decisions:docs/plans/2026-11-30-a-plan-names-its-ticket.md
phases: [2]
status: done
---
Part of [A plan names its ticket, and claim sees it](https://github.com/fredericrous/decisions/blob/main/docs/plans/2026-11-30-a-plan-names-its-ticket.md).
This repository carries Phase 2: the board reports a plan's `ticket:` key
(`tickets[].plan_id`, `--ticket`, exit 1 on an unreadable repository or
plan, the count line), and the rule `survey-trimmed` at deny.

## Code review

- greenbelay: backend, lang:rust, unix, architect (tui left out: a refusal, one board line and a JSON field, with no interaction)

## Implementation review

- implementation-review: approve-with-changes, Delta approve-with-changes; fixed `build`'s flag argument, exit 1 on a failed worktree or branch listing; deliberate: empty `---\n---` front matter exits 1 (fails closed, never written), no broken-metadata test; plan record in the decisions PR. 101k + 59k, 90 + 61 s.
- backend: approve-with-changes, Delta approve-with-changes; fixed CRLF / unclosed front matter, one deadline under `--ticket`; deliberate: a failed merged check fails toward a hold (`--steal` overrides). 71k + 31k.
- lang:rust: approve-with-changes, Delta approve-with-changes; fixed RefCell → Result, nested keys; deliberate: string errors (printed once, no caller branches), extra full-board git calls, one value-flag list per loop. 64k + 30k.
- unix: approve-with-changes, Delta approve; fixed `--ticket -h`, the total deadline; deliberate: no `--` (pre-existing; a usage error). 87k + 30k.
- architect: approve-with-changes, Delta approve; fixed `plan_id` documented as the undertaking's id; deliberate: extract the ticket scan at the next board change. 61k + 30k.
