---
canonical: decisions:docs/plans/2026-12-07-programmes-approval-covers-ticket-previews.md
canonical-plan-id: p-01M9943DWX3ZP81DZ29MFWXGW3
phases: [2]
status: active
---
Part of [A programme's approval covers its tickets' previews](https://github.com/fredericrous/decisions/blob/main/docs/plans/2026-12-07-programmes-approval-covers-ticket-previews.md)
(ADR-0098). This repository carries Phase 2: the push-preview gate passes a
UI push whose landed plan names an open ticket of an approved or standing
programme map, and journals it `programme`.

## Code review
- greenbelay: backend, lang:rust, architect, unix (tui left out: one stderr hold line and one journal word, both asserted by tests; architect for reading another repository's map format; unix for the git child environment and path validation)
