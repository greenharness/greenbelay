+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# a ruling about a program that does not read stdin is dropped

## Question

[t36](t36-ruling-verdict-matches-clause.md) drops a `fine` whose clause holds
the whole phrase `not read`. A clause such as `does not read stdin` is a
statement about the code under review, not the reviewer's own non-reading, so
the rule drops a genuine ruling. The only cost is a lost ruling, not a wrong
one. Should the `not read` match narrow to the reviewer's own non-reading
(for example `not read` as the clause's subject, or `did not read`), and
what does it keep?

## Look at

- `crates/greenbelay-process/src/candidates_block.rs`: the `fine` branch of
  `Ruling::contradicts_clause`.
- `~/.claude/greenbelay/rulings/*.jsonl`: `fine` and `violation` records whose
  clause contains `does not read`.

## Answer looks like

A merged PR, or a research Resolution with the reason to keep the current
match, showing which clauses a narrower match keeps, with a test for
`does not read stdin` and for `I did not read` / `unruled`.
