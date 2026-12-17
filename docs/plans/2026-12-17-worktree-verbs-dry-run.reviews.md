# Full reviews: worktree verbs dry run

Round 1 (sonnet-5-5), all approve-with-changes: backend 5 findings, rust 6, tui 4, unix 5. Rejected: rust#4 (probe a locked worktree: documented gap), tui#2 (`dry-run:` stderr prefix), tui#3 (a fetching line exists).

Round 2: backend, rust, tui approve-with-changes; unix approve. Carried into implementation (medium or low, no body edit):
- backend: `Outcome.path` vs the `would` line (resolved in code: `Outcome::dry` carries the line); stop cases compare the real verb's code and reason.
- rust: a test that dry runs write no ref and no worktree; check whether bootstrap config is read before `worktree add`; cite the boolean parser (the `--dry-run=x` test is the evidence).
- tui: a path with a space (line and JSON `path` agree); the `would` line is the verdict.
- unix: the JSON `dry-run` status is additive.
