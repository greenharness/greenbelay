+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: 0 misses seen in the only journal window left (14 h); a miss leaves no journal trace, so no change filed.

1. **Trace.** A miss leaves none in `~/.claude/greenbelay/journal.log*`.
   `map_git` returns `None` for a timeout, a failed spawn and a plain git
   failure alike. `programme_of` turns it into a `programme_cause` ("... (or
   git timed out)"), and `preview.rs` prints it only as `cause:` / `fix:` on
   stderr when the push needs approval. The journal line for that hold is a
   bare `push-preview deny denied <worktree> ...` with no cause, and no
   `programme` line is written (those appear only on a pass).
2. **Count.** The journal keeps 11 rotations of 256 KB: the oldest line is
   2026-12-13 14:20, the newest 2026-12-14 04:40, so about 14 h of the 7-day
   week (the week 2026-12-08 to 12-14 cannot be recounted). In that window:
   17 `programme` passes (all `-wt-t…` pushes in kb-vision-wt-t02 and
   greenrack-wt-t01 passed, status approved), and 0 approval holds in a
   `-wt-t…` worktree. The 15 `-wt-t…` denies are all command-shape denials
   (`unreadable: …`). Seven approval denies sit in `-wt-f…` worktrees of
   standing maps (happier-wt-f05 x6, website-builder-wt-f89-red x1); their
   cause is not in the journal, so a miss cannot be told from a real cause.
3. **Decision.** 0 holds of the asked kind: no change filed, per the ticket.
   Caveat for the next reader: the count is a floor over 14 h, and the same
   blindness would hide a miss. If a programme push is ever held while its
   map reads approved or standing, file the one-stderr-line change then
   (naming the map read that timed out); the journal's rotation size is why
   a week cannot be counted later.
