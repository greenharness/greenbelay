# Full reviews: the inbox hint names relais new-ticket

Round 1 (sonnet), all accepted and merged into one wording:

- backend, approve-with-changes (68k tokens, 122 s): `new-ticket` writes an empty ticket, so removing the line on exit 0 loses its text; `--due`; a repository with no map; `--help` proves nothing.
- lang:rust, approve-with-changes (45k, 52 s): the lost text; no map.
- tui, approve-with-changes (30k, 54 s): the lost text; `--due`; "the plan's open map".
- unix, approve-with-changes (25k, 49 s): the lost text; a closed map exits 8; single quotes.

Round 2 (sonnet), on body 63f169a3d6f4:

- backend (16k, 19 s), lang:rust (13k, 12 s), tui (11k, 8 s): approve.
- unix, approve-with-changes (28k, 29 s), low, carried: a name with an apostrophe breaks the single quotes.

Final review, codex (gpt-6-astra): approve-with-changes, two medium findings, carried:

- the notice does not say to take the inbox before filing (`docs/index.md`, the read contract);
- an interrupted `new-ticket` (exit 130 or 143) or a failed write leaves a reserved id; a blind retry allocates another.
