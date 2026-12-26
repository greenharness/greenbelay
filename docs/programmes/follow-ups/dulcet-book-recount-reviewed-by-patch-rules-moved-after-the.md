+++
type = "task"
mode = "afk"
status = "open"
blocked_by = ["dear-plains-stop-a-regenerated-heads-md-from-blocking-the-ru"]
repos = ["greenbelay"]
+++
# Recount reviewed-by-patch-rules-moved after the HEADS.md fix

## Question

Does `reviewed-by-patch-rules-moved` fire after the `HEADS.md` fix, and should
the carry stay?

## Look at

- The pass files' `how` field under `~/.claude/greenbelay/implementation-review/`;
  the raw journal reaches back only about two days.
- Closed ticket sable-puzzle for the baseline: 0 rules-moved carries against 130
  full re-runs in 3.3 live days.

## Answer looks like

- Counts of rules-moved carries and full re-runs over one week, and keep or drop.

## Done when

The counts and decision are in this ticket's Resolution. Start a week after the
fix of dear-plains is installed on this host.
