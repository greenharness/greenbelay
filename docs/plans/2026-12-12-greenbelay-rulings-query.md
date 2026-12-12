---
status: active
branch: prog/follow-ups/f223-greenbelay-rulings-query
repos: [greenbelay]
ticket: decisions:follow-ups/f223-greenbelay-rulings-query
---
# greenbelay rulings: publish where the ruling files live

## Goal

`greenbelay rulings [--json]` prints the existing ruling files
(`<config dir>/greenbelay/rulings/<repo>.jsonl`), as decided in f220: one
path per line, or `{"schema": 1, "files": [...]}`, sorted. Read only; it
never opens a file, so the record format stays greenspotter's.

## Non-goals

The retro's change (f224 in skills). Opening or parsing records.

## Code review

- greenbelay: backend, lang:rust, unix

## Behaviour

- No rulings directory, or one with no `*.jsonl`: exit 0, no lines (`files: []`).
- Unreadable directory (exists, cannot be listed) or no config dir: one stderr line, exit 1.
- Only regular `*.jsonl` files count; sorted by name; absolute paths.
- Unknown argument: usage on stderr, exit 2. `--help` exits 0.

## Phase 1

1. `candidates_block::rulings_dir()` shared by the writer and `list_rulings()`.
2. `src/rulings.rs` and the `Sub::Rulings` wiring and help line.
3. `tests/rulings.rs`: empty, one, several, unreadable dir, bad flag.
4. A paragraph in `docs/implementation-review.md` ("Candidates and rulings"); CHANGELOG line.
