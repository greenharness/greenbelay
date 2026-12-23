# Full reviews: match agent guidance names case-insensitively

- backend (sonnet): round 1 approve-with-changes: `AGENTS.override.md` (accepted), drop the `claude*.md` prefix (rejected: the ticket requires it). Round 2 approve-with-changes: both resolved; carried into implementation: the doc and changelog also name `AGENTS.override.md`. 29k + 31k tokens, 105 s + 37 s.
- lang:rust (sonnet): round 1 approve-with-changes: `AGENTS.override.md`, near-name rows (both accepted). Round 2 approve. 27k + 21k tokens, 169 s + 60 s.
- tui (sonnet): approve-with-changes: say in the doc and changelog what matches (accepted). 23k tokens, 239 s.
- unix (sonnet): approve, no findings. 18k tokens, 145 s.
- codex: not run, usage limit on both launches.
