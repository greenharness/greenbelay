# Full reviews: Drive the write-time sidecar damage through the binary

## Round 1 (body a3764a744d95)

- backend (sonnet), approve-with-changes, 28k, 26 s. 1 [high] the
  "still a symlink to `b`" check cannot fail: `write_atomic` writes through
  the link, so assert `b` is still a FIFO (accepted). 2 [medium, remove]
  freeing the blocked helper thread protects nobody and can itself hang
  (accepted). 3 [low] the child wait has no deadline; the pre-run write
  through a link to `b` would block (accepted).
- lang:rust (sonnet), approve-with-changes, 34k, 34 s. 1 [high] as backend 1
  (duplicate). 2 [medium] as backend 3 (duplicate). 3 [low] add a mutation
  row showing the test can fail (accepted). 4 [low] create FIFOs with the
  `mkfifo` command, not `extern "C"` with a per-platform `mode_t` (accepted).
- tui (sonnet), approve, 18k, 16 s. 1 [low] step 2 should assert the
  "audit above is complete" claim and a non-empty stdout (accepted).
- unix (sonnet), approve-with-changes, 28k, 22 s. 1 [high] as backend 1,
  plus no `*.tmp` (duplicate; a temp file exists only on the write path,
  which a FIFO `b` already rules out). 2 [medium] as backend 3 (duplicate).

## Round 2 (body 86c5b2e3b553)

- backend: approve; all three resolved, no new finding, 31k, 7 s.
- lang:rust: approve; all four resolved, 33k, 6 s.
- tui: approve; resolved, 19k, 4 s.
- unix: approve; both resolved, 33k, 6 s.

codex: not run (ticket session).
