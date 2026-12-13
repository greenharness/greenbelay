+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# the roll-up watermark is one second, so same-second records split across a rotation

## Question

The roll-up's `W` line holds the newest folded record's timestamp, in whole
seconds. `journal::tally_in` skips journal records at or below it. Two journal
records written in the same second can end up on either side of a rotation:
one in the generation `rotate` folds, the other in the live journal. The live
one is then at the watermark and is skipped. So it is never counted, or it is
folded a second time later, and the `R`, `K` and `D` rows miscount by one.
Found by the codex review of scheduled-retro t03 (inbox, 2026-12-11). Would a
record cursor (generation id plus offset) count each record exactly once?
Or is a miscount of one per rotation small enough to accept?

## Look at

- `crates/greenbelay-guard/src/rollup.rs`: the `W <ts>` line, `watermark`
  and its parse.
- `crates/greenbelay-guard/src/journal.rs`: `rotate`, and the watermark skip
  in `tally_in`.
- `crates/greenbelay-guard/src/flagged_sessions.rs`: the session-counting
  fold's watermark.

## Answer looks like

A test with two records in the same second, split across a rotation, that
shows the miscount. Then either a cursor that counts each record once, kept
readable by older binaries (their unknown lines are carried through), or a
Resolution that measures how often it happens and accepts the miscount.
