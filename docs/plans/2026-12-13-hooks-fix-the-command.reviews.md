# Full reviews: hooks fix the command

## Full reviews (reference)
- backend (sonnet, 22k, 38 s): approve-with-changes; ask vs allow, pipefail scope, other hooks' updatedInput, agent cost, observability. Round 2 (21k, 27 s): 6 findings, #1 applied, #2-#6 carried (spike gates PR a; pipe-to-tail guard; rollback actor; downgrade check; critical files). Final delta: approve.
- architect (23k, 24 s): approve-with-changes; allow vs prompt, Stance consumers, ship at advise first, agent rewrite contract.
- rust (24k, 32 s): approve-with-changes; ask semantics, pipefail leak, quoting safety, exhaustive stance matches.
- unix (20k, 33 s): approve-with-changes; pipefail scope, argv-equivalence check, precedence.
- tui (20k, 25 s): approve-with-changes; visible note, stance consumers, explicit deny stays deny, plain-text status.
- po (17k, 23 s): approve-with-changes; success and rollback numbers, meaning-preservation checks, PR order, shadow period.
- backend delta on the dialect line (19k, 14 s): resolved; carried: the dialect gate comes before stance (note in CHANGELOG, PowerShell no-op test).
- codex: not installed or not run.
