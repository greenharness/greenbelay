# Full reviews: name the known writers in home-fingerprint-drift

## Carried into implementation

- `Nothing to restore.` only when no path is listed (an unreadable file is unknown).
- `diff` decides "modified" without looking at `reduced`.
- Only a bare `[greengate]` header (nothing after `]`) is dropped when emptied.
- Cut `trusted`/`knownidentity` lines pass the same line test; the branch header test parses the quoted name (it may hold `]`).
- Tests: the emptied header; a continuation line, LF and CRLF.
- The remedy sets `CLAUDE_CONFIG_DIR` too (codex 2).

## Verdicts

- backend (sonnet-5-5): approve-with-changes (round 1: remedy beside a "not checked" note; cost check skipped the JSON writer; pilot isolation; blind spot), round 2 and delta approve-with-changes. About 47k + 57k + 62k tokens, 98 s.
- lang:rust (sonnet-5-5): approve-with-changes twice (JSON key order; truncation note; first greengate write; root round trip). Rejected: a 5 ms bound against the old binary, host noise. About 49k + 57k, 105 s.
- tui (sonnet-5-5): approve-with-changes twice (heading rule; "listed file"; "Nothing to restore."; `~/`). About 31k + 37k, 70 s.
- unix (sonnet-5-5): approve-with-changes twice (one read; part round trip; continuation line; header cut; trailing newline). About 42k + 49k, 131 s.
- codex (high effort): approve-with-changes. High, applied: a cut section git cannot read stays unexplained. Medium, carried: `CLAUDE_CONFIG_DIR` in the rerun instruction.
