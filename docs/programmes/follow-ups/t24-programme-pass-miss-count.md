+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
due = "2026-12-14"
+++
# Count the programme pass's silent misses

## Question

Since greenbelay 6.26.1 (t22), a map read that outlives the shared deadline
is a miss, and a miss falls back to the approval path with no message. A
slow map repository can therefore turn a programme pass into a hold without
anyone seeing why. How often did that happen in the week 2026-12-08 to
2026-12-14?

1. Find whether a miss leaves any trace (journal line, hook output). If it
   leaves none, say so: that is the first answer.
2. Count the misses, and the push-preview holds in `-wt-t…` worktrees whose
   map was approved or standing (those are misses in disguise).
3. Above 0 holds of that kind: file the change that makes a miss visible
   (one stderr line naming the map read that timed out).

## Look at

- `crates/greenbelay-process/src/programme.rs` (`map_git`, `wait_by`)
- `~/.claude/greenbelay/journal.log*`
- `t21-programme-pass-week-one.md` (same week, same pass; run them together)

## Answer looks like

The count, and either "no change" or the filed ticket for a visible miss.
