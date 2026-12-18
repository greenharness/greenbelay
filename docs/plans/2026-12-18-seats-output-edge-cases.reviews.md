# Full reviews: plan-panel --seats: output edge cases

Round 1 (sonnet-5-5), body 575 words:

- backend approve-with-changes (16k tokens, 16 s): Windows open-choice exit unchecked (accepted: a helper unit-tested on every OS); name the test commands (accepted); `\foo` case (accepted); a windows profile (rejected: no such profile, windows-latest runs the unit tests); deliberate line on an unreadable file (accepted).
- lang:rust approve-with-changes (29k, 30 s): `write_stdout` then exit 3 does not compose (high, accepted: `Result`-returning helper); slot defuse would rewrite the seat's plan path (accepted: brief only); NotADirectory (accepted); `!cfg!(windows)` test form (accepted); dash check before the spawn (accepted).
- tui approve-with-changes (16k, 19 s): write error keeps exit 1 (accepted); Windows claim untested (accepted); Debug-escaped key (accepted); copy-pasteable path (rejected: already `<repo>/<path>`).
- unix approve-with-changes (14k, 19 s): exit rule (high, accepted); strict closed-pipe test (accepted; `/dev/full` replaced by the helper's unit test); Unix wording of `C:foo` (accepted); restore the mode (accepted).

Round 2 (resumed, delta):

- backend approve-with-changes (22k, 12 s): all resolved. New: `\foo` "refused everywhere" (rejected: `inside()` already refuses a leading `\` on every OS); Picture rows stale (carried into implementation); a plan path holding the slot (carried: the one known exception).
- lang:rust approve-with-changes (33k, 10 s): all resolved. New: "empty stderr" is wrong, the hint line prints (carried: the test checks for no `panicked`); share the `write:` message with `write_stdout` (carried).
- tui approve (19k, 10 s): all resolved; NotADirectory MSRV (rejected: MSRV 1.85 ≥ 1.83).
- unix approve-with-changes (18k, 11 s): slot-in-path exception (carried); leading backslash on Unix (rejected: pre-existing behaviour); NotADirectory MSRV (rejected: MSRV 1.85).

codex: not run (drive session).
