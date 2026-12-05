# Full reviews: Pin the hook lock budget in tests

## Round 1 (body bd6d4f2682b2)

- backend (sonnet, 16.6k, 16 s): approve-with-changes. 1 [medium] pure parse fn, accepted; 2 [low] `0` budget, accepted; 3 [low] no-override ≥2 s check, rejected as a duplicate of lang:rust 5.
- lang:rust (sonnet, 22.2k, 21 s): approve-with-changes. 1 [medium] pure parse fn, accepted; 2 [low] stale "2 s" doc comments, accepted; 3 [low] `hook_with(cmd: Command)`, accepted; 4 [low] `lock_within` never returns early, rejected as a plan edit (a code fact, confirmed at lock.rs:80-91); 5 [low] `abc` real-input check, accepted.
- tui (sonnet, 14.1k, 14 s): approve-with-changes. 1 [medium] test setting, no literal 2 s, accepted; 2 [medium] in-test `abc` case, rejected (a 2 s real wait breaks tests.no-real-waits; covered by lang:rust 5); 3 [low] silent fallback stated, accepted; 4 [low] exact load command, accepted with 25 loops.
- unix (sonnet, 15.3k, 18 s): approve-with-changes. 1 [medium] precedence, ms, silent fallback, accepted; 2 [medium] 1500 ms ceiling, rejected (an ignored override waits 2 s alone, so < 2 s fails deterministically); 3 [low] `bin()` env_remove, accepted; 4 [low] `0` case, accepted.

## Round 2 (body 4b1bdb8ec0a1)

- backend (22.4k, 10 s): approve; all resolved, no new finding.
- lang:rust (25.8k, 9 s): approve; set the pin after `bin()` returns (done in code).
- tui (16.6k, 6 s): approve; carried into implementation: print `took=<ms>` for `--nocapture`, set the pin after `bin()` (both done in code).
- unix (17.9k, 9 s): approve; withdrew the 1500 ms ceiling.

codex: skipped, a ticket session on a one-phase test fix.
