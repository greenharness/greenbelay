# Full reviews: Plan-review no-match pre-filter

Round 1 (sonnet): backend approve-with-changes (5: whole-file memory, red test cannot observe a parse, needle ends with ` sha=`, Real match row, Cost row numbers; 23k, 26 s); lang:rust approve-with-changes (5: high, red test cannot go red, use a stub `Reader`; memory; no UTF-8 check; serde_json needle, rejected as moot; skip count; 23k, 27 s); tui approve-with-changes (3: progress line, rejected, the filtered scan is the byte read; error-text row; RSS; 15k, 14 s); unix approve-with-changes (4: nested-JSON escaping, filter only plain ASCII; byte search and RSS; error row; baseline definition; 19k, 19 s). Applied by hand (overlapping patches).

Round 2 (sonnet, resumed): tui approve (1 low: Match fixture from the real block writer). backend approve-with-changes (Non-goals still says `str::contains` over a UTF-8 buffer, contradicting Behaviour; Picture lacks chunks/` sha=`/re-open; try `memchr::memmem` before a holds-until). lang:rust approve-with-changes (medium: jump to the needle's first byte rather than bare `windows().any()`; short reads over `impl Read` with a 1-7 byte test reader; one reused buffer). unix approve-with-changes (retry `Interrupted`, 1-byte reader test; Real match must not write rows). All 9 carried into implementation: no body edit after round 2.

Codex: skipped (programme ticket agent, cost).
