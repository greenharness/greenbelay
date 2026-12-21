+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
due = "2027-01-04"
+++
# Graduate `pnpm-store-prune` to `deny` after its observe period

## Question

Rule `pnpm-store-prune` shipped at `observe` with `max_stance` `deny` and `irreversible: true` (t79, PR #576). Its `per_1000` value of 0.1 is an estimate from a hand-written corpus, not a measurement. Once the rollup shows no false positives over the observe period, the rule graduates to `deny` through the usual evidence path.

## Look at

- `crates/greenbelay-guard/src/rules/pnpm_store_prune.rs`: the rule and its stance.
- `greenbelay graduate pnpm-store-prune`: the graduation command, the same path as t01.
- The rollup output for `pnpm-store-prune` over the observe period: the false-positive count is the evidence.

## Answer looks like

When the rollup shows no false positives for `pnpm-store-prune` over its observe period, `greenbelay graduate pnpm-store-prune --to deny` runs and exits 0, and the rule reads `deny` in the rule table. The graduation is recorded in this ticket's Resolution. If the rollup shows a false positive, this ticket holds with the case named and is not graduated.

## Handoff

2026-12-21: held: observe period not elapsed. The rule landed on main the day it shipped and is in no release yet (v6.36.0 predates a35a3df7), and the installed `greenbelay` is 6.35.0, so `greenbelay rollup` cannot show a `pnpm-store-prune` row yet. The observe window is two weeks, counted from the install of the first release that carries the rule; `due` is the earliest date it can end. At the due date, first check that the installed `greenbelay status` lists `pnpm-store-prune`; when it does not, or when it was installed less than two weeks earlier, hold again with the new date. decided-by: agent (ADR-0080): a two-week window, the 14-day check t01/t09 used.
