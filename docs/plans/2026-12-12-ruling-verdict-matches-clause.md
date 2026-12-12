---
status: active
branch: prog/follow-ups/t36-ruling-verdict-matches-clause
repos: [greenbelay]
ticket: greenbelay:follow-ups/t36-ruling-verdict-matches-clause
plan-id: p-01M9KZRK1N8Q41QCSF1KXH81D6
---
# ruling records never contradict their clause

## Review panel

👉 **Decide:** none — approve if dropping a contradicting ruling (never rewriting it) is the whole ask.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, rust, tui, unix (sonnet).
**Changed by review:** filter inside the `find` predicate; whole-word `not read`; a ` contradicted=N` journal token.
**Verdicts:** 4 approve-with-changes in round 1 and round 2; words 225 → 381 (fixes to unverifiable statements). Carried into implementation: N counts candidates whose every ruling is dropped (second pass in `excerpt()`), token omitted at N=0; the 48-record scan is exploratory; hand-written scan, no `regex` dependency; `none - …`/`none (…)` forms noted as a gap; `unruled` whole-word.

## Goal

greenbelay never writes a `greenspotter.ruling/1` record whose verdict its own
clause contradicts: a `violation` whose clause says fine, or a `fine` for a rule
the reviewer did not read.

## Non-goals

The reviewer prompt and the `Candidates:` grammar are unchanged. Records already
written are not rewritten. greenpiste and amont-agent writers are other repositories.

## Code review

- greenbelay: backend, lang:rust, unix, tui

## Behaviour

`Reviewed::disposed()` is the one place a ruling becomes a record (`excerpt()` and `append_rulings` both read it). The contradiction check goes inside its `find` predicate, so a genuine later ruling for the same id wins over a contradicting first one. A contradicting ruling counts as undisposed and no record is written; the exit status and stdout are unchanged:

- `violation` whose clause opens with the whole word `none`, `no` or `n/a`, followed by end or one of `;`, `.`, `,`, `:` (leading backtick, quote, paren and `*` trimmed, case-insensitive). `none of the paths validate input`, `nonexistent …`, `normal` and `no leak found` are kept.
- `fine` whose clause opens with the word `unruled`, or contains the whole-word phrase `not read` (a non-alphanumeric boundary on both sides; `did not read` is covered). `cannot read`, `not ready` and `not readable` are kept; `does not read stdin` contains the phrase and is dropped, a known cost (a dropped `fine` is only a missing ruling).

The journal excerpt keeps its prefix and gains a trailing ` contradicted=N` token when N rulings were dropped, so `candidates-undisposed` caused by a dropped ruling is told from a missing one.

## Phases

- [ ] Phase 1 — `Ruling::contradicts_clause` and its use in `Reviewed::disposed`, with tests: `crates/greenbelay-process/src/candidates_block.rs`

## Verification

`cargo test -p greenbelay-process candidates_block` passes new tests: a `violation`/`none.` and a `fine`/`unruled` ruling each write no record via `append_rulings` and count as undisposed with `contradicted=1`; a contradicting first ruling followed by a genuine one for the same id records the genuine one; genuine `violation`/`fine` rulings, `none of the paths validate input`, `nonexistent …`, `normal`, `no leak found`, `cannot read the cache`, `not ready` are kept. Run over the existing `~/.claude/greenbelay/rulings/greenbelay.jsonl` the matcher flags the records the ticket counts (29 violation, 19 fine across tools, greenbelay's share only); extra hits are read by hand. Clippy and fmt clean.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=f0e346015753 -->
