---
status: done
---

## Full reviews (reference)

- Round 1: backend, lang:rust, tui, unix all approve-with-changes (56k/108 s, 56k/61 s, 37k/28 s, 46k/57 s). Findings: read the `hand-off:` line as a signal; scope the second run; real-input verification; name the tests; keep the TREE block in the advice; do not say "stopped at a login"; state the paraphrase limit; update the module header.
- Round 2: backend approve-with-changes (22k, 23 s; `hand-off:` must also match `chrome-pilot`, applied), lang:rust approve-with-changes (27k, 26 s), tui approve-with-changes (23k, 24 s), unix approve (15k, 16 s). Backend on the final body: approve (14k, 8 s).
- Carried: run the login case's hook before any other check of that tree (lang:rust); the advice says `none:` counts only from a landed, approved plan (tui).
- Codex: not run, the account is at its usage limit until 2027-01-06.
