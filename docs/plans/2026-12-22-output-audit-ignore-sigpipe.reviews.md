# Full reviews: output-audit ignores SIGPIPE

Round 1 (all approve-with-changes, applied): the other writes of the command
would panic once SIGPIPE is ignored; the stderr note appears on every
`--fingerprint` run so the test cannot expect empty stderr; the closed-reader
test must close the read end before the spawn (`std::io::pipe` is above the
MSRV); signal 13 is not 141; no `changes/` directory.

Round 2: backend, tui, unix approve; rust approve-with-changes (low).
Carried into implementation:
- Non-goal wording for the exit status of a closed stderr (2 and 3 are kept).
- `pipe()` without CLOEXEC lets a parallel spawn briefly inherit the read end.
- No test forces a failed migration, so that one write is checked by review.
- The test asserts the note and no panic, not a single stderr line.
