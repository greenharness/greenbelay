# Full reviews: preview page written in the first millisecond

| seat | model | round 1 | round 2 | tokens | seconds |
|---|---|---|---|---|---|
| backend | sonnet-5-5 | approve-with-changes | approve | 34k + 26k | 93 + 19 |
| lang:rust | sonnet-5-5 | approve-with-changes | approve | 28k + 22k | 63 + 36 |
| unix | sonnet-5-5 | approve-with-changes | approve | 22k + 18k | 48 + 14 |
| tui | sonnet-5-5 | approve | approve | 17k + 12k | 11 + 5 |
| codex | default | approve | - | - | - |

Findings, all applied:
- backend, rust: the 6,000-run check had to run the old sleep test against the fix; a backdated page passes with the bug in place.
- backend: say the no-mtime refusal stays; name `written_before` in the picture.
- rust: pin the exact unit-test boundaries.
- unix: open the page for writing before `set_modified` (Windows).
