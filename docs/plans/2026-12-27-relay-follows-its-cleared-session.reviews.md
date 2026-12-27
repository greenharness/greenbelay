# Reviews: A relay follows its cleared session

## Full reviews (reference)

Round 1 (all sonnet): architect approve-with-changes (58k, 76 s): unversioned log
read across tools (blocking, accepted: `v: 1` + docs/rules.md); duplicate after a
second clear (rejected for a source-side settle); firing state during the
command (accepted); Goal says attached (accepted). po approve-with-changes (40k,
58 s): live pilot, successor chain (rejected, settled at source), vacuous replay,
release (all others accepted). lang:rust approve-with-changes (50k, 68 s): idle
before run, root-store settle (rejected), pilot time, live successor check.
unix approve-with-changes (49k, 53 s): pilot variables and window, settle the
failed log (accepted). tui approve-with-changes (44k, 71 s): pilot, settle,
`/reset` and `/new`, idle before run, `$.ui.log` (all accepted). backend
approve-with-changes (62k, 100 s): six findings, all accepted.

Round 2 (resumed): architect approve-with-changes, #5 low: settle after a failure
before the clear too (carried into implementation). po approve. lang:rust
approve-with-changes, #5 low: live and unit checks wait past `MIN_GAP_MS`
(carried). tui approve. unix approve. backend approve-with-changes: #7 low,
picture lacks the settle line (carried); #8 medium, same `MIN_GAP_MS` wait
(carried). codex (gpt, high effort) approve-with-changes: #1 high, a late rejection after movement resurrects a settled relay (applied); #2 medium, `size_evidence.rs` counts a dispatched slash submit as submitted even when its run then fails (carried into implementation).

