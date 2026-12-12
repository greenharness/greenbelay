---
status: active
branch: prog/follow-ups/f223-greenbelay-rulings-query
repos: [greenbelay]
ticket: decisions:follow-ups/f223-greenbelay-rulings-query
plan-id: p-01M9M6BRXZ5XGYR8XJYHSE686A
---
# greenbelay rulings: publish where the ruling files live

## Review panel

**Decide:** none — approve if f220's decided shape, built as is, is the whole ask.
📍 greenbelay · 3 phases · next: Phase 1 (built before review; reviewed after). Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** Verification section; symlink, sort, exit-1 wording; unreadable test via a file where the directory belongs.
**Verdicts:** round 2: rust approve, backend, tui, unix approve-with-changes; 13 medium/low findings carried into implementation (closed-stdout test, stderr wording, newline caveat in docs, symlink and writer-path checks); rejected: `--null`, TTY hint (outside f220), backend's conditional `adds=contract` (a query decided by f220, no new module); words 192 → 315.

## Goal

`greenbelay rulings [--json]` prints the existing ruling files
(`<config dir>/greenbelay/rulings/<repo>.jsonl`), as decided in f220: one
path per line, or `{"schema": 1, "files": [...]}`, sorted. Read only; it
never opens a file, so the record format stays greenspotter's.

## Non-goals

The retro's change (f224 in skills). Opening or parsing records.

## Code review

- greenbelay: backend, lang:rust, unix, tui (architect left out: no new contract beyond the decided query)

## Behaviour

- No rulings directory, or one with no `*.jsonl`: exit 0, no lines (`files: []`).
- Unreadable directory (exists, cannot be listed, or is not a directory) or no config dir: one stderr line, exit 1, empty stdout.
- Only regular `*.jsonl` files count; sorted by path; absolute when the config dir is (same resolution as the writer); a symlink to a file counts, a dangling one or a directory does not. `--json` is the form for odd names (lossy only for non-UTF-8 ones).
- Unknown argument: usage on stderr, exit 2. `--help` prints to stdout, exit 0. A closed stdout is silent (no panic).
- Not adopted from review: a TTY hint and `--null` (beyond f220's decided shape; `--json` covers odd names).

## Verification

- No rulings dir: exit 0, empty stdout; `--json` prints `{"schema":1,"files":[]}`.
- `b.jsonl`, `a.jsonl`, `c.txt` and a directory `x.jsonl`: exactly a then b, absolute.
- A file where the directory belongs: one stderr line, exit 1.
- `--bogus`: exit 2.

## Phases

- [x] Phase 1 — `rulings_dir()` and `list_rulings()` shared with the writer: `crates/greenbelay-process/src/candidates_block.rs`
- [x] Phase 2 — the verb, its wiring and help line, with a subprocess shape test (empty, none, one, several, a directory named `x.jsonl`, a non-jsonl file, unreadable via a file where the directory belongs, bad flag): `src/rulings.rs`, `src/main.rs`, `tests/rulings.rs`
- [x] Phase 3 — the documentation paragraph and the changelog line: `docs/implementation-review.md`, `CHANGELOG.md`

## Observed (before the push)

- `rulings --json` in an empty config dir: `{"schema":1,"files":[]}`, exit 0.
- `rulings --bogus`: `greenbelay: rulings: unknown argument '--bogus'`, usage, exit 2.
- A file where the directory belongs: `greenbelay: rulings: cannot read <dir>: Not a directory (os error 20)`, exit 1.
- `rulings | head -0`: the process dies of SIGPIPE (141), no output on stderr.
- On the real config dir, `rulings --json` lists the 39 `<repo>.jsonl` files.
- The writer-path check is covered by construction: the writer and the query both call `rulings_dir()`. `cargo test --workspace` passed except one hook test that this change then fixed (stdout through a print macro), rerun green.

## Full reviews (reference)

- backend: round 1 approve-with-changes (Verification, symlink/absolute wording); round 2 approve-with-changes (conditional `adds=contract` rejected; tests for sort, symlinks, writer path carried; merge Phase 3 into 2 not taken).
- lang:rust: approve-with-changes, then approve (note: JSON is lossy for non-UTF-8 names; closed-stdout test carried).
- tui: approve-with-changes twice (error wording and usage text carried; TTY hint rejected).
- unix: approve-with-changes twice (`--null` rejected; BrokenPipe-only silence, exit-code docs and newline caveat carried).

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=283a3ec7deeb -->
