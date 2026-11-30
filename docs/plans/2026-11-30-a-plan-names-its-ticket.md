---
canonical: decisions:docs/plans/2026-11-30-a-plan-names-its-ticket.md
phases: [2]
status: active
---
Part of [A plan names its ticket, and claim sees it](https://github.com/fredericrous/decisions/blob/main/docs/plans/2026-11-30-a-plan-names-its-ticket.md).
This repository carries Phase 2: the board reports a plan's `ticket:` key
(`tickets[].plan_id`, `--ticket`, exit 1 on an unreadable repository or
plan, the count line), and the rule `survey-trimmed` at deny.

## Code review

- greenbelay: backend, lang:rust, unix, architect (tui left out: a refusal, one board line and a JSON field, with no interaction)
