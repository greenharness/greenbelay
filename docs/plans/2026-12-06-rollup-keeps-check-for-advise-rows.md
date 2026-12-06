---
status: done
branch: prog/follow-ups/t19-rollup-keeps-check-for-advise-rows
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t19-rollup-keeps-check-for-advise-rows
plan-id: p-01M94E42HPPJ59HMFJE0TKJYEP
---
# The rollup keeps `check=` for advise rows

## Review panel

👉 **Decide:** none — approve if a per-check `K` row beside the `R` rows is the right way to keep `check=`.
📍 greenbelay · 1 phase · next: commit, implementation review, land. Panel: backend, lang:rust, tui, unix (sonnet-5-5).
**Changed by review:** `--json` shape stated; `check=-`/empty/whitespace write no `K` row; lower-bound and no-backfill limits named.
**Verdicts:** 4 approve-with-changes in round 1, backend resolved in round 2; 2 carried (old-binary survival fixture, whitespace cases); words 219 → 379 (×1.73, spec fixes only); remove 0, merge 0.

## Goal

`rollup.log` keeps a per-`check=` count of `advise advised` firings, so a recount of a rule at advise (push-browser-check, follow-ups t01/t09) needs no journal extract. `K` counts begin at the first fold after the upgrade; earlier weeks still need the extract.

## Non-goals

- Changing the text table, the journal format or the rollup `FORMAT` header.
- Counting `check=` for stances other than `advise`.
- Keeping `K` counts exact across binaries: an older binary carries `K` lines without folding into them, so `checks` is a lower bound until every binary is upgraded.

## Design

- `journal::Row` gains `check: Option<String>`, read from the excerpt's `check=` token.
- A new rollup line `K <week> <rule> <check> <arm> <n>`, written beside the `R` rows (which stay as they are); only for stance `advise`, outcome `advised`, with a `check=`.
- A `check=` token that is empty, `-` or holds whitespace writes no `K` row (the token stops at whitespace); `unknown` is an ordinary value. `K` rows prune with the same week cutoff as `R` rows and are written through the existing atomic rewrite.
- Old rollups have no `K` rows and parse as before; an older binary carries `K` lines through a rewrite as unknown lines, so the header stays `greenbelay-rollup-v1`.
- `RuleReport.checks` (live arm, rollup rows plus unfolded journal rows) and a `checks` object in the `--json` output: `"checks": {"<check>": n}`, always present, `{}` when empty; rows without `check=` are not counted in it.

## Phases

- [x] Phase 1 — `crates/greenbelay-guard/src/journal.rs` (Row.check), `crates/greenbelay-guard/src/rollup.rs` (K rows, report, JSON, tests), `src/main.rs` (test literal)

## Verification

- Fixture journal with `advise advised check=X` rows: `K <week> r X live <n>` in the rendered rollup and `checks.X` equal in `--json`; deny and check-less rows add none; an old rollup with no `K` rows parses with empty `checks`; `K` lines survive a rewrite (`cargo test -p greenbelay-guard rollup`).
- `greenbelay rollup --json | jq .` on the real journal parses and shows `checks` for push-browser-check (smoke only; the fixture tests are the gate).

## Code review

- greenbelay: backend, lang:rust (unix, tui, architect left out: an additive `--json` key and a `K` line only this crate reads, no new flag, no new module)

Your steps: none.
Observed: `cargo test -p greenbelay-guard rollup` → ok (26 tests in the module's run, including `advised_rows_of_the_advise_stance_keep_their_check`, `the_report_and_json_carry_checks_for_live_advise_rows`, `a_rollup_without_k_rows_still_reads_and_k_rows_survive_a_rewrite`). `greenbelay rollup --json` on the real journal, newest week, push-browser-check → `checks` = `{"missing": 13, "stale": 8}`; output parsed as JSON.

## Implementation review

- implementation-review round 1: approve-with-changes; fixed the stale doc comment, added the unfolded-journal and empty-`check=` tests, reworded `check_of`'s comment; candidates both fine.
- Delta: all resolved except results recording, done in this commit.
- code-review backend: approve-with-changes, 3 low; `deliberate: pre-arm journal rows are historic and only undercount, the check-name set is closed (missing/stale/unknown/gap/unreachable), stale K rows from an older writer are bounded by the next new-binary fold`.
- code-review lang:rust: approve-with-changes, 2 low; `deliberate: a signature tidy (ref_option) and a fixture comment, no behaviour; a code change would re-open every review for a nit`.


Decision log: the body-sha moved after the panel only by ticking Phase 1 and recording observed results.

## Full reviews (reference)

Round 1: backend, lang:rust, tui, unix, each approve-with-changes (json shape, retention, verification inputs, mixed-binary lower bound, no backfill). Round 2 backend: all resolved; carried: an old-parser survival fixture (existing `unknown_line_kinds_survive_a_fold` covers the carry path) and explicit whitespace fixture cases.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,tui,unix body-sha=3515cc4a95be -->
