# Reviews: bounded run review leftovers

## Full reviews (reference)

Round 1 on body d2cbed9ba581 (all sonnet-5-5):

- backend: approve-with-changes (20k, 17 s). 1 low: verify the holds-until marker (accepted). 2 low: `cargo build --workspace` as the visibility check (accepted). 3 low: pin_check failure path untested (folded into lang:rust 2). 4 low: dateless holds-until like its siblings (accepted).
- tui: approve (16k, 12 s). 1 low: pin_check unit test (rejected: duplicate of lang:rust 2; the arm is a bare `why.to_string()`). 2 low: the waiver names its end condition (accepted).
- unix: approve-with-changes (17k, 15 s). 1 medium: holds-until on the `spawning` field, not in `on_signal` (accepted). 2 medium: test `Slot.spawning` after a failed spawn (rejected: `run_bounded_for` passes `own_group: false`, and `run_spec` touches the Slot only when it is set). 3 low: keep `GreentopoFailed::NotInstalled` (accepted). 4 low: exit-code check (rejected: no exit path changes).
- lang:rust: approve-with-changes (31k, 34 s). 1 medium: `Program` pub(crate), `program()` private (accepted). 2 medium: a `review_brief` test of the RunError mapping (accepted). 3 low: clock-dependent `sleep` test (rejected: tests are `cfg(unix)`, 5 s against 200 ms). 4 low: holds-until beside the line-85 sibling (accepted).

Round 2 on body 8e7d8af046e5: backend approve-with-changes (26k, 13 s, no new finding); lang:rust approve (34k, 21 s); tui approve (29k, 19 s); unix approve (31k, 57 s).

Codex (gpt-6-astra, high): approve-with-changes, 1 medium, carried into implementation: `greenbelay-process` is published to crates.io, so narrowing `features_block::Program` and `program()` removes API a consumer could name. Carried as a release note: the crate is published only so `greenbelay` resolves it by version, in lockstep, and the ticket asks for the narrowing; no major release.
