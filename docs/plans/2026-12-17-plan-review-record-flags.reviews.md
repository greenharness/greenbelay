# Full reviews: plan-review record flags

Round 1, 2 and the final delta: backend, rust, unix and tui all returned approve-with-changes.
Round 1 findings were all accepted. Round 2: only backend#1 (never read stdin with a flag) was applied; the rest were carried.

## Carried into implementation (must be built and tested)

- Exit precedence 2, then 3, then 1 or 0; exit 1 = every listed row already exists; a test for re-recording and a partial listing.
- Open check and append under the ledger's existing lock; rows in one append so SIGINT/SIGTERM leaves all or none.
- EPIPE on stdout ignored, exit code unchanged; test closes the pipe.
- stderr lines: success `recorded N rows (transcript: <path>)`, unchanged `unchanged: all N rows already recorded`, exit 3 `N findings open: ...rerun...`; plain text; tests assert message text (unknown token lists valid ones, duplicate names both flags, `--repos` mismatch prints both lists and exits 2).
- `--note` containing `=` or a comma stored unsplit; USAGE example.
- `--quiet` was proposed by tui; take only if cheap.
