+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# rescan the ruling files with the final t36 rules

## Question

[t36](t36-ruling-verdict-matches-clause.md) counted 31 `violation` and 22
`fine` records with its first rules, against the ticket's 29 and 19. The
`no` rule was narrowed afterwards and the scan was not rerun, and its
Resolution calls the scan "same rules". What do the local ruling files
contain under the final rules, and does the Resolution's count need a
correction?

## Look at

- `~/.claude/greenbelay/rulings/*.jsonl`: the local ruling records.
- `crates/greenbelay-process/src/candidates_block.rs`: `Ruling::contradicts_clause`
  as it stands on main.

## Answer looks like

The count of `violation` and `fine` records that the final
`contradicts_clause` would drop, with the clause openings that account for
each, and one line stating whether t36's Resolution needs a correction
(recorded as this ticket's Resolution; the closed t36 file is not edited).

## Resolution

gist: the final `contradicts_clause` drops 29 `violation` and 19 `fine` records in the f05 window, as the greenspotter ticket counted; t36's Resolution needs a correction of its scan line only.

Scan: a Python port of `Ruling::contradicts_clause` as on main at 83b30a92 (t36 and t39 merged: `no` ends only at `;` or `.`, `none`/`n/a` take `,` `:` and ` - …` / ` (…)`, curly quotes, `not read` as a whole phrase), run over `~/.claude/greenbelay/rulings/*.jsonl` (4618 `violation`/`fine` records, 3476 of them since 2026-11-13).

- Since 2026-11-13 (the f05 window): 29 `violation` and 19 `fine`, all greenbelay for `violation`; `fine` is greenpiste 11, greenbelay 7, amont-agent 1. This equals the ticket's 29 and 19.
- Whole files: 33 `violation` (greenbelay 29, amont-agent 4, all before the window) and 22 `fine` (greenpiste 11, greenbelay 7, amont-agent 4).
- `violation` openings: `none. fine: "…` (about 20), `none;`, `none.`, `no. fine: …`, `none — fine: …`, `n/a — fine as …`, `none. line 91/93 …`, `none. scope: …`.
- `fine` openings: `I did not read` (10), `unruled. the r…` (4), `I could not re…` and clauses holding `not read` mid-text (7).

Correction: t36 reported 31 and 22 with "same rules"; the final rules give 29 and 19 in the window (33 and 22 over the whole files), so its line "flagged 31 violation and 22 fine (the ticket: 29 and 19)" was a first-rules count and its "same rules" was wrong. The behaviour t36 shipped is unaffected: the window now matches the ticket's counts. The closed t36 file is not edited.
