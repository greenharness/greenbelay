---
status: approved
branch: prog/follow-ups/f259-greenbelay-rulings-low-findings
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/f259-greenbelay-rulings-low-findings
---
# `greenbelay rulings` edge cases carried from review

## Goal

Fix the three low findings carried from greenbelay#471, each with a test:

1. a bare `--` ends the options (no positional argument exists, so anything
   after it is still an unknown argument);
2. a non-UTF-8 file name is never converted lossily: the text form writes the
   raw bytes on unix; the JSON form, which cannot hold them, exits 1 naming
   the file (`{:?}` escaped) and prints nothing;
3. a relative `CLAUDE_CONFIG_DIR` gives absolute paths, as the docs say:
   `rulings_dir()` makes the directory absolute against the current directory.

## Steps

1. `src/rulings.rs`: accept `--` once; raw-byte text output; JSON refuses a
   non-UTF-8 path.
2. `rulings_dir()` in `candidates_block.rs`: `std::path::absolute`.
3. Tests in `tests/rulings.rs`: `--`, `-- x`, non-UTF-8 name in both forms
   (unix), relative config dir. Changelog entry under Unreleased.
