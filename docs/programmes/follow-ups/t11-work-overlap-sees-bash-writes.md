+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# work-overlap sees writes made through Bash

## Question

On 2026-11-30 a duplicate of decisions `code-size-signals` t10 was written
in `greenbelay-wt-t10-size`, beside a live `greenbelay-wt-size-notice`
doing the same ticket, and `work-overlap` never fired: the edits went
through Bash (python and sed heredoc writes), and the rule reads only Edit,
MultiEdit and Write. Should `work-overlap` also fire on a Bash command that
writes into a tracked file of a repository another live session works in,
and how does it tell a write from a read without false alarms?

## Look at

- `crates/greenbelay-guard/src/rules/work_overlap.rs` and the activity reader
  it shares with `greenbelay board` (`docs/board.md` § `work-overlap`).
- The shell analysis's write targets (redirects `>`/`>>`, `tee`, `sed -i`,
  `python - <<EOF` with `open(..., "w")` is opaque) and how
  `workspace-root-write` already reads Bash write targets.
- The plan "A plan names its ticket" (decisions
  `docs/plans/2026-11-30-a-plan-names-its-ticket.md`), which left this out of
  scope; `claim` now asks the board, so this is the last of the four misses.

## Answer looks like

A plan: which Bash write shapes count (redirect, `tee`, `sed -i`, a known
writer), what an opaque write does (nothing, or a journalled `unknown`), the
stance it ships at, and a backtest count over 30 days of how often a Bash
write landed in a repository with another live session, with false-positive
samples read.
