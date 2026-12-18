---
status: done
branch: prog/follow-ups/t70-seats-output-edge-cases
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t70-seats-output-edge-cases
plan-id: p-01MA49ZFCYDVEQR0NSP14TW0Q8
---
# plan-panel --seats: output edge cases

## Review panel

👉 **Decide:** none — approve if a few-line fix per edge case beats closing any of them.
📍 greenbelay · 1 phase · 661 words · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5); codex: not run.
**Changed by review:** open-choice writes through a Write helper (3 on ok or EPIPE, 1 otherwise); slot defused in the brief only; NotADirectory continues.
**Verdicts:** 3 approve-with-changes, 1 approve; 5 carried into implementation; words 575 → 661 (×1.15).
📄 Full reviews: [2026-12-18-seats-output-edge-cases.reviews.md](2026-12-18-seats-output-edge-cases.reviews.md)

## Picture

```
item                         verdict  where
{shared brief} in any text   fix      defuse(): becomes [shared brief]
unreadable named file        fix      count_lines(): `unreadable: <err>`
greentopo key "-x"           fix      decisions(): a gap, never a flag
open-choice println!         fix      write_stdout, then exit 3
drive path "C:foo"           fix      inside(): a Prefix is outside
cap stub ignores --top       fix      stub prints `$3` keys, needs --top
```

Each of the six carried edge cases, its verdict, and where the fix lands.

## Goal

Fix the six edge cases the `--seats` review carried, each with a test; none is closed, each fix is a few lines.

- `{shared brief}` anywhere in the brief (a greentopo verdict, a top-level name, a counted path) is written `[shared brief]` by `defuse()`, so the brief never holds the slot. A seat's review block is left as it is: its plan path is the file the seat opens.
- A named file whose lookup fails with anything but `NotFound` or `NotADirectory` is the gap `unavailable: file: <repo>/<path>: unreadable: <error>`; only those two go on to the next repository, and a file absent from every repository stays `not found`. Deliberate: a file that exists but cannot be read is reported, not masked by a copy in another repository.
- A key from `greentopo relevant` that starts with `-` is never passed to `greentopo resolve`; it is the gap `unavailable: greentopo resolve <key>: starts with "-", not passed`, the key Debug-escaped (`{:?}`) so it cannot forge a line.
- The two open-choice JSON lines are written by a helper over any `Write`: a written line or a `BrokenPipe` exits 3, any other write error prints `plan-panel: write: <error>` and exits 1, never 3 with no JSON. On Unix `plan-panel` keeps SIGPIPE's default, so a closed pipe still ends it by the signal; on Windows `println!` panicked (exit 101).
- A named path with a drive prefix (`C:foo` on Windows) is `outside repository` from the lexical check; on Unix it is an ordinary relative name.
- The cap test's stub greentopo prints as many keys as `--top` asks for and fails without it.

## Non-goals

- No new flag or exit code; no output change beyond the gap texts above and the defused slot.
- No change to which verbs ignore SIGPIPE.

## Stock option

None: every change edits an existing function of an existing verb; no new source file.

## Phases

- [x] Phase 1 — `crates/greenbelay-process/src/plan_seats.rs` (defuse, count_lines, decisions, inside), `src/main.rs` (the two open-choice writes, through a helper with a unit test) and `tests/plan_seats.rs` (slot in a verdict, unreadable file, dash key, open choice on a closed pipe, cap stub honouring `--top`); a unit test for the drive prefix.

## Verification

- A stub whose `resolve` verdict holds `{shared brief}`: stdout holds the slot exactly once per seat and none in the brief, which reads `[shared brief]`.
- A named file at mode 000 (skipped when it is still readable, as under root; the mode restored after) prints `unavailable: file: tool/<path>: unreadable:`, never `not found`; a path through a file (`src/main.rs/x`) stays `not found`.
- A ranking holding `-h`: its gap is printed with the key escaped, the stub's argv log never shows `resolve -h`, and `k.one` still resolves.
- The open-choice helper, unit-tested on every CI OS against a writer that succeeds, fails `BrokenPipe` and fails otherwise: 3, 3, 1. Through the binary on Unix, a closed stdout gives exit 3 or signal 13 with an empty stderr.
- `inside("C:foo")` and `inside("C:\x")` equal `!cfg!(windows)`; `\foo` and `\\?\x` are refused everywhere (windows-latest runs the unit tests).
- The cap stub exits non-zero without `--top 21`; the test still counts 20 keys and the truncated gap.
- `cargo test -p greenbelay-process plan_seats`, `cargo test --bin greenbelay open_choice` and `cargo test --test plan_seats` report 0 failures; `make check` passes.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: gap text only, no output format or flag change)

## Observed results

- relais run run-662e5dd306b2f-c4a4 (sonnet, 1 attempt) accepted: `cargo test --workspace --all-features`, clippy and fmt pass in place; the code commit's pre-commit gates pass (27 checks).
- `tests/plan_seats.rs`: the slot test counts one `{shared brief}` per seat and reads `see [shared brief] here` in the brief; the mode-000 file prints `unavailable: file: tool/src/secret.rs: unreadable:` and `src/main.rs/x.rs` stays `not found`; the `-h` key is a gap and the argv log shows `resolve k.one` only; the open choice on a closed stdout exits 3 or by signal 13 with no `panicked`, and with no rerun hint on the signal path; by hand, a terminal gives exit 3 and `( sleep; plan-panel --seats ) | true` gives 141 with no panic; the cap stub exits 9 unless its second argument is `--top` and prints `$3` keys, and the test still sees 20 keys and the truncated gap.
- Carried from round 2 and done: the closed-pipe test checks for no `panicked` (stderr is never empty: a plan-id note and the hint print); `write_failed` is shared by `write_stdout` and the open choice; the Picture's first and fourth rows describe the plan before review (the Goal is right).


## Implementation review

- implementation-review (opus): r1 approve-with-changes (repository canonicalize error named: fixed; "empty stderr" wording: deliberate, Observed results record the real check); Delta blocking `errors.typed-values` (a bare `u8` status): fixed, `open_choice` returns `io::Result<()>`; confirming Delta approve. 75k, 92k, 101k tokens.
- backend (sonnet): r1 approve-with-changes, all deliberate (pipe race, NotADirectory on Windows, first unreadable wins, dash keys count against the cap); Delta approve; confirming approve.
- lang:rust (sonnet): r1 approve-with-changes (Debug-compared ExitCode, seat-count arithmetic: fixed; closure, first unreadable wins: deliberate); Delta approve; confirming approve.
- unix (sonnet): r1 approve-with-changes (rerun hint after exit 1: fixed; race note); Delta approve; confirming approve.
- Final tree fcba84cc: four approve, no finding open; after the rebase over #557 (no shared file), all four approve again on a28078bd.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,tui,unix body-sha=ba4930fed78e -->
