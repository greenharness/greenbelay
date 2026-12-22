# Full reviews: GEMINI.md counts as guidance

Round 1 (five approve-with-changes, all applied): the rate-tool check passed
even at zero, because every kind prints a row and `kind_of` matches
`KINDS[:-1]` (all five seats); no recount although Non-goals named one; the
written lists that go stale were not named; delta briefs also read the
fingerprint; the hook run was not isolated; the picture named no mechanism.

Round 2: lang:python and unix approve; backend, lang:rust and tui
approve-with-changes. Carried into implementation:
- (medium, backend and lang:rust) `--until 2026-10-13` reads a window whose
  transcripts are mostly deleted: recount over the retained transcripts instead,
  and record the total tool calls and the first day beside the count.
- (low, tui) the picture does not say that `-shape` fires only when the write
  grows the file past 8,192 bytes; Behaviour does.

`greenbelay plan-review record` was not written: the ledger lock was held for
30 s, and the plan was edited before a retry.
