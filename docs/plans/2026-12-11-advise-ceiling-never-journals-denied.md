---
status: active
branch: prog/follow-ups/f47-greenbelay-advise-outcome-denied
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/f47-greenbelay-advise-outcome-denied
---
# An advise-ceiling rule never journals `denied`

## Goal

Pin that no rule capped below `deny` writes `outcome=denied` to the journal. The ticket saw `denied` for `agent-guidance-written` (2026-11-12), as for the screenshot rule before it.

## Findings

On origin/main every path to `outcome_of` takes its stance from `stance::resolve`, whose `ladder` applies `.min(rule.max_stance)` (since 6.0.0); `raise_for` clamps `denyAgents` and `final_stance` clamps the confirm floor. The roll-up (`rollup.log`, folds from 2026-11-16) has no `denied` row for any of the 12 rules capped at advise or the one capped at observe (`zsh-unquoted-word-split`), rechecked by id; `agent-guidance-written` reads `advise advised` only. The 11-12 rows were rotated out of the journal before this ticket, so the sighting cannot be reproduced. Two fixed `outcome: "denied"` writes (`src/hook.rs`, implementation-review store guards) bypass `outcome_of` but belong to uncapped rule ids. Nothing to fix in `outcome_of`; the counts built on the journal need no recheck.

## Non-goals

No change to the journal format or to any rule's stance.

## Code review

- greenbelay: none — one test and a `pub(crate)` on `outcome_of`.

## Phases

1. `src/rule_table.rs`: a test over every rule of the table with `max_stance < Deny`: the stance asked for `deny` (config) or raised by `denyAgents` resolves within the ceiling and `outcome_of` of it is not `denied`. `outcome_of` becomes `pub(crate)` for it.

## Verification

| Input | Expected | Actual |
| --- | --- | --- |
| `cargo test --bin greenbelay a_capped_rule` | passes | 1 passed |

## Decision log

- 2026-12-11: no `## Review panel`: a test-only change under an approved programme; one implementation review at F4b.
