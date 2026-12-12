+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# ruling verdict check misses none-dash, none-paren and curly quotes

## Question

[t36](t36-ruling-verdict-matches-clause.md) drops a `violation` whose clause
opens `none` or `n/a` (followed by `;`, `.`, `,` or `:`), or `no` (followed by
`;` or `.`). A clause that opens `none - …` or `none (…)`, or that quotes
with curly quotes, still writes a `violation` that its clause contradicts.
Should `Ruling::contradicts_clause` match those forms too, and how should it
treat curly quotes?

## Look at

- `crates/greenbelay-process/src/candidates_block.rs`: `Ruling::contradicts_clause`
  and the word-boundary rule t36 added.
- `~/.claude/greenbelay/rulings/*.jsonl`: `violation` records whose clause
  opens `none -` or `none (`.
- The t36 tests: `a_verdict_its_clause_contradicts_is_no_ruling`.

## Answer looks like

A merged PR in which a `violation` whose clause opens `none -` or `none (`
is dropped, with a test for each, and in which `none of the paths validate
input` and the other kept clauses stay kept.

## Resolution

gist: `contradicts_clause` drops a `violation` whose clause opens `none`/`n/a` followed by ` - …`, ` – …`, ` — …` or ` (…)`, and treats curly quotes like straight ones; `no` keeps its narrow form.

`none-of-the-above`, `none(x)`, `none -1` and `none of the paths validate input` stay kept; a test covers each form. See `docs/plans/2026-12-12-ruling-none-dash-paren-curly.md`.
