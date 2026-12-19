# Full reviews: Give the held-ledger tests their own deadline

All seats ran on sonnet-5-5; Codex ran last.

## Round 1 (body 3183423178df)

- backend, approve-with-changes (16k, 19 s): 1 self-test in every binary that includes `common` (accepted); 2 Verification never runs the self-test (accepted); 3 margin arithmetic (rejected: the 5 s asserts state the scale); 4 helper should drop stdin itself (accepted).
- lang:rust, approve-with-changes (19k, 23 s): 1 self-test placement (duplicate of backend 1); 2 item-level `#[allow(dead_code)]` (accepted, extended to `write_fake`); 3 signature and `cfg(unix)` (accepted); 4 stdin on early exit (covered by backend 4); 5 `held` filter (satisfied by the separate file).
- tui, approve-with-changes (13k, 15 s): 1 `next:` as a pasteable grep (rejected: noise in a panic); 2 scope the `pgrep` (accepted); 3 cap the stderr tail (rejected: one short line).
- unix, approve-with-changes (13k, 16 s): 1 self-test placement (duplicate); 2 bounded 500 ms drain join (accepted); 3 a leftover process fails verification (accepted).

## Round 2 (body f0c17d4e6658)

- backend, approve-with-changes (20k, 13 s): unscoped `pgrep -x sleep`; assert on recorded child pids instead (carried into implementation).
- lang:rust, approve (21k, 9 s): unique sleep marker; the 500 ms join is an `is_finished` loop (carried).
- tui, approve (15k, 9 s): pid check; say the self-test passes having caught the panic (carried).
- unix, approve-with-changes (14k, 7 s): unique sleep marker (carried).

## Codex (gpt, high effort)

- approve-with-changes: 1 [high] a normal exit left the drain join unbounded (accepted, trimmed edit); 2 [medium] the revert check cannot reach the stale-holder runs, add a second mutation (carried).

## Delta after Codex (body 674796493e8e)

- backend, lang:rust, tui, unix: approve-with-changes, medium/low only (22k/22k/16k/16k, 6–13 s). Carried: the descendant-held-pipe path gets its own panic text that does not blame `lock_ledger`; a second self-test (`sh -c 'sleep … & exit 0'`); the child in its own process group so both failure paths kill descendants; state the drain bound as `max(deadline_end, now + 500 ms)`.
