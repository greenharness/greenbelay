---
status: done
branch: prog/follow-ups/t40-ruling-does-not-read-stdin
repos: [greenbelay]
ticket: greenbelay:follow-ups/t40-ruling-does-not-read-stdin
plan-id: p-01M9KZT40DOESNOTREADSTDIN01
---
# a ruling about code that does not read is kept

## Goal

A `fine` ruling whose clause describes the code under review (`does not read stdin`) is recorded. Only the reviewer's own non-reading drops it.

## Non-goals

The `violation` rules, `unruled`, the reviewer prompt and records already written are unchanged.

## Code review

- greenbelay: lang:rust

## Behaviour

In `Ruling::contradicts_clause`, a `fine` clause is the reviewer's own non-reading when it starts with the whole phrase `not read`, or contains the whole-word phrase `did not read`, `didn't read`, `have not read` or `haven't read` (case-insensitive, boundaries as today). Kept: `does not read stdin`, `the parser does not read the file`, `cannot read`, `not read-only`. Dropped: `I did not read the rule`, `not read.`, `'not read'`, `unruled`. Cost of the narrowing: `the code did not read stdin` is still dropped (a lost ruling, never a wrong one); `the rule was not read` is now kept, a rare miss.

## Phases

- [x] Phase 1: narrow the match and extend the test in `crates/greenbelay-process/src/candidates_block.rs`

## Verification

`cargo test -p greenbelay-process candidates_block` passes with `does not read stdin` kept and `I did not read` / `unruled` dropped. The local corpus (`~/.claude/greenbelay/rulings/*.jsonl`) holds no `fine` record with `does not read`; every `I did not read …` clause stays dropped. Clippy and fmt clean.

## Observed (before the push)

- `cargo test -p greenbelay-process candidates_block` passes: `does not read stdin` and `the parser does not read the file` kept; `I did not read the rule`, `I didn't read the rule`, `not read.`, `'not read'`, `unruled` dropped.
- Corpus scan: 0 `fine` records with `does not read`; the `I did not read …` clauses (12) all stay dropped.
- Clippy `-D warnings` and `cargo fmt --check` clean.
- ADR-0079 target cause: none; this is a fix to the guidance itself (the ruling filter), recorded here.
- Curly apostrophe (`didn’t read`) slips past, as curly quotes already do (`holds-until` names the gap): `deliberate: lost ruling only`.

## Implementation review

- implementation-review: round 1 approve (two test gaps); Delta approve, both resolved. Optional comment wording ("did not read" also covers `have not read`): `deliberate: left so the reviewed tree stays bound`.
