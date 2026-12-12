+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# ruling records write a verdict their clause contradicts

## Question

greenspotter f07 (greenspotter#92) found ruling records whose verdict and
clause disagree. In the f05 window (`--since 2026-11-13`), 29 records read
`violation` while their clause opens "none." or "no;" (fine), and all 29 were
written by greenbelay (`tool` field). 21 of them are current-format
(`greenspotter.ruling/1`) records that `greenspotter learn` now sets aside. 19
`fine` records say "unruled" or "I did not read" (greenpiste 11, greenbelay 7,
amont-agent 1), all old-format so far. Where does greenbelay derive the
verdict from the reviewer's answer, and how should it refuse or correct a
verdict its own clause contradicts, and record an unread rule as no ruling
rather than `fine`?

## Look at

- `crates/greenbelay-process/src/candidates_block.rs`: where `verdict` and
  `clause` are set and written (`"ruling"`, `"clause"`).
- `~/.claude/greenbelay/rulings/*.jsonl`: the contradicting records.
- greenspotter `docs/formats.md` (`verdict`, `clause`) and `src/learn.rs`:
  the rule `learn` uses to set them aside.
- greenpiste and amont-agent write the "unruled" `fine` form too: a ticket in
  their follow-ups maps if they still do.

## Answer looks like

A merged PR in which greenbelay never writes a `violation` whose clause says
fine, nor a `fine` for a rule it did not read, with a test for each.

## Resolution

gist: `Reviewed::disposed` skips a ruling whose clause contradicts its verdict, so no record is written for it; the journal excerpt adds `contradicted=N`.

The verdict is derived in `ruling_line` (the first word of the reviewer's line) and written unchecked by `append_rulings`. Now `Ruling::contradicts_clause` drops a `violation` whose clause opens `none`/`n/a` (with `;.,:`) or `no` (with `;` or `.`), and a `fine` whose clause opens `unruled` or holds the whole phrase `not read`; a genuine later ruling for the same id still counts. Tests: `a_verdict_its_clause_contradicts_is_no_ruling`, `a_contradicting_ruling_writes_no_record_and_is_counted`, `a_genuine_ruling_after_a_contradicting_one_for_the_same_id_counts`. An ad hoc Python scan (same rules) of `~/.claude/greenbelay/rulings/*.jsonl` flagged 31 violation and 22 fine records (the ticket: 29 and 19). Gaps: `none - …` and curly quotes slip past; `does not read stdin` is dropped (a missing ruling only). greenpiste and amont-agent write the "unruled" `fine` form too: not changed here. Plan: docs/plans/2026-12-12-ruling-verdict-matches-clause.md.
