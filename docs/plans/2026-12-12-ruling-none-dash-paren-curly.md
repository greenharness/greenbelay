---
status: done
branch: prog/follow-ups/t39-ruling-none-dash-paren-curly
repos: [greenbelay]
ticket: greenbelay:follow-ups/t39-ruling-none-dash-paren-curly
plan-id: p-01M9M46D1WQ3W49GEG6T52DXGH
---
# ruling none-dash, none-paren and curly quotes

## Review panel

👉 **Decide:** none — approve if `none - …`, `none (…)` and curly quotes only widen the existing drop of a contradicted `violation`.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, rust, tui, unix (sonnet).
**Changed by review:** a per-entry flag so `no` gets no dash rule; a dash needs whitespace after it (`none -1` kept); the `holds-until` comment reworded; fuller cases.
**Verdicts:** round 1 two approve-with-changes, two approve; round 2 approve; 1 carried (pre-release `contradicted=` baseline); words 182 → 338 (fixes to unverifiable statements).

## Goal

`Ruling::contradicts_clause` drops a `violation` whose clause opens `none - …`, `none (…)` (and the same for `n/a`), and treats curly quotes like straight ones.

## Non-goals

`no` keeps ending only at `;` or `.`: `no - …` and `no (…)` stay kept, as `No, the guard is missing` is a finding. The `Candidates:` grammar and records already written are unchanged.

## Code review

- greenbelay: backend, lang:rust, unix, tui

## Behaviour

- After `none` or `n/a` (a per-entry flag in the `contradicts_clause` table; `no` does not get it), whitespace followed by `-`, `–`, `—` or `(` ends the word, checked on the rest after the trailing quote trim. A dash must be followed by whitespace or the end (`none -1` stays kept); a bare `-` or `(` with no whitespace before it does not match. `none-of-the-above`, `none(x)`, `none of the paths validate input` and `nonexistent` stay kept. What follows a `(` is not inspected, so `none (or few) of the paths…` also drops: a false hit costs one undisposed candidate, an accepted limitation.
- The leading and trailing trim sets gain the curly quotes `‘ ’ “ ”`, so `“none”.` and `“no”.` match. The `holds-until` comment is reworded to name only what still slips past.

## Phases

- [x] Phase 1 — `contradicts_clause`, its test and the `holds-until:` comment (it now lists only what still slips past: `no - …` and non-English clauses): `crates/greenbelay-process/src/candidates_block.rs`

## Verification

`cargo test -p greenbelay-process candidates_block`: for `Violation`, `none - x`, `none (x)`, `n/a - x`, `n/a (x)`, `none – x`, `none — x`, `none  -  x`, `“none”.`, `‘none’`, `”none”`, `“no”.` are dropped (`contradicts_clause()` true); `Fine` with `‘not read’` or `“unruled”` is contradicted (true); kept (false): `none of the paths validate input`, `none-of-the-above`, `none(x)`, `none -1`, `no - the guard is missing`, `no (the guard is missing)`. Clippy `-D warnings` and `cargo fmt --check` clean. In production the `contradicted=` count in the journal excerpt is the signal: a jump after release means over-matching.

## Observed (before the push)

- `cargo test -p greenbelay-process candidates_block` → pass, with every dropped and kept case of Verification in `a_verdict_its_clause_contradicts_is_no_ruling`.
- Exploratory scan of `~/.claude/greenbelay/rulings/*.jsonl` (all tools, not a gate): 32 `violation` records open `none`/`n/a`; the new rules match all 32, none is left over.
- `cargo clippy -p greenbelay-process --all-targets -- -D warnings` and `cargo fmt --check` clean.

## Implementation review

- implementation-review: approve, no findings (opus).
- backend: approve; `deliberate: none (…)` drops what follows the opener, the `contradicted=` count is the signal.
- lang:rust: approve; `deliberate: three-field tuple and fixed-length arrays kept, local and small`.
- unix: approve, no findings. tui: approve; `deliberate: U+2018 in CLOSING tolerates mismatched quotes`.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=9fbe6461fbb5 -->
