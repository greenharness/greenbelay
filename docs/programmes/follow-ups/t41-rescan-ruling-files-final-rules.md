+++
type = "task"
mode = "afk"
status = "open"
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
