+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# The rollup keeps `check=` for advise rows

## Question

The weekly rollup (`~/.claude/greenbelay/rollup.log`) drops the `check=` field
of `advise advised` lines, so counting unreachable advices needed an extract of
the journal (follow-ups t01 and t09). Keep `check=` in the rollup for advise
rows, so that the next recount of a rule at advise needs no agent.

## Look at

- The rollup writer in `src/` (grep `rollup.log`), and its tests.
- `docs/programmes/follow-ups/t09-push-browser-check-day-14.md`, Resolution.

## Answer looks like

A PR where a rollup row for an `advise` outcome carries a per-`check=` count,
with a test, and the rollup's reader still reads old rows.
