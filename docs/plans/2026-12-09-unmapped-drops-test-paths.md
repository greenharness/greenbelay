---
status: done
branch: prog/feature-map/t23-unmapped-drops-test-paths
repos: [greenbelay]
adrs: [ADR-0093]
ticket: decisions:feature-map/t23-unmapped-drops-test-paths
plan-id: p-01M9DGQZH0AV7PRFYNGVTT0E5W
---
# Unmapped drops test paths

## Review panel

👉 **Decide:** none — approve if counting test paths as `excluded` (not listing them) is the right reading of "only product code is unmapped".
📍 greenbelay · 2 phases · 1 release · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5).
**Changed by review:** near-miss cases (`tests_util.rs`, `testsuite/`, root `tests.rs`) and a table test; concrete scratch-repo run; path assumption stated.
**Verdicts:** round 1 four approve-with-changes; round 2 three approve, unix approve-with-changes (low); 4 carried; words 538 → 637 (×1.18); remove 0, merge 0.

Carried into implementation: reword the Behaviour cap line (excluded paths never count against the 20-line cap); the scratch-repo run needs a base commit and a commit on top; add a case with more test paths than the cap and assert the full `excluded` count.

📄 Full reviews: [2026-12-09-unmapped-drops-test-paths.reviews.md](2026-12-09-unmapped-drops-test-paths.reviews.md)

## Picture

```
 changed paths --> greencrag for --> unmatched
                                        |
                     is_excluded? ------+------ no --> unmapped: <path>
                      yes: docs/ changes/ .adr/       (product code)
                      NEW: a tests/ segment,
                           a tests.rs file
                        |
                        v
                   excluded N (counted, no line)
```

A test path leaves the `unmapped:` lines and joins the `excluded` count, beside the document prefixes already there.

## Goal

The features block in `review-brief` stops listing test files as `unmapped:`. ADR-0093 calls a changed path no feature owns unmapped, and the t10 pilot measure (decisions `docs/programmes/feature-map/t10-pilot-measure.md`) found that relais PR #755's unmapped finding listed three test files beside the one product file: noise, since the rubric maps only product code. A test path is counted as `excluded`, like `docs/`, `changes/` and `.adr/` already are.

## Non-goals

- Test layouts other than Rust's: `__tests__/`, `*.test.ts`, `test_*.py`, `*_test.go`. The pilot repository is relais (Rust); the fleet rollout (t11) is where other layouts come in.
- Moving the exclusion into greencrag's `for` (the `holds-until` on `EXCLUDED_PREFIXES` still stands).
- Any change to which features match, the closing line's shape, or the lead text.

## Behaviour

- A changed path with a `tests` directory as any of its segments (`tests/review_brief.rs`, `crates/relais/tests/cli.rs`) or whose file name is `tests.rs` (`crates/relais/src/programme/tests.rs`) gets no `unmapped:` line, and counts under `excluded N` in the closing line.
- A product path (`crates/relais/src/cli/mod.rs`) still gets its `unmapped:` line and counts under `unmapped N`.
- Excluded test paths no longer use the cap on `unmapped:` lines, and `excluded N` sums the document prefixes and the test paths; the existing cap test stays green.
- A path that only contains the letters (`src/tests_util.rs`, `src/contests/a.rs`, `testsuite/a.rs`) is product code and stays unmapped.

## Design

- `is_excluded` in `crates/greenbelay-process/src/features_block.rs` keeps the prefix check and adds `is_test_path`: split the path on `/` (the same repo-relative, `/`-separated paths `is_excluded` already receives; a leading `./` or absolute path is out of scope); true when any segment but the last is `tests`, or the last is `tests.rs`. A nested `a/tests/b.rs` is covered.
- Tests (unit, in the module's `tests`, a new function `test_paths_are_counted_as_excluded_not_unmapped` beside `unmapped_paths_are_capped_and_the_excluded_prefixes_are_counted_apart`, which stays unchanged and passing): a render with `crates/relais/src/cli/mod.rs`, `tests/a.rs`, `crates/relais/tests/b.rs`, `crates/relais/src/programme/tests.rs`, a root-level `tests.rs`, `src/contests/c.rs`, `src/tests_util.rs` and `testsuite/a.rs` unmatched gives exactly four `unmapped:` lines (`cli/mod.rs`, `contests/c.rs`, `tests_util.rs`, `testsuite/a.rs`), none for a test path, and `unmapped 4; excluded 4`. A second, table test calls `is_excluded` directly, a bare file named `tests` among its cases (not excluded).
- The doc comment on `EXCLUDED_PREFIXES` and `is_excluded` is reworded: documents and test code are excluded, since neither is product code.

## Phases

- [x] Phase 1 — exclude test paths: `crates/greenbelay-process/src/features_block.rs`, `CHANGELOG.md`
- [x] Phase 2 — patch release after the merge, as a `chore/release-<version>` PR then a `v<version>` tag (the `tag-release` skill); the ticket's answer is a released greenbelay: `Cargo.toml`, `Cargo.lock`, `greenharness.toml`, `CHANGELOG.md`. Shipped as greenbelay 6.28.1 (release PR #435).

## Verification

- `cargo test -p greenbelay-process features_block` passes, the new test among them and `unmapped_paths_are_capped_and_the_excluded_prefixes_are_counted_apart` unchanged, and fails with `is_test_path` returning false.
- A piloted run: `greenbelay review-brief` in a scratch repository with a `features/` map and three changed files, `tests/a.rs`, `src/b.rs` and the plan `docs/plans/p.md`, prints `unmapped: src/b.rs` only (`grep -c '^unmapped: '` is 1), and the closing line reads `unmapped 1; excluded 2`; the exit status is 0, as before the change.
- `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` clean; the commit gate passes.
  Observed: `cargo test -p greenbelay-process features_block` 32 passed, the three new tests and the unchanged cap test among them. With `is_test_path` forced false, `cargo test … features_block::tests::test_paths` failed both render tests (the filter left the table test out of that run). The scratch run (base commit, then `tests/a.rs`, `src/b.rs` and `docs/plans/p.md` added, `--base origin/main`) printed only `unmapped: src/b.rs`, `unmapped 1; excluded 2` (the second excluded is the plan under `docs/`), exit 0; the installed 6.28.0 printed `tests/a.rs` too, `unmapped 2; excluded 1`. Clippy, fmt and `cargo test --workspace` ran in the commit gate and passed.

## Code review

- greenbelay: lang:rust (backend, unix and tui left out: one pure path predicate in an existing renderer, no I/O, no CLI surface change)

## Implementation review

- implementation-review (opus) approve-with-changes, 38k, 34 s: Verification observations recorded, Phase 1 ticked, pack refresh noted below; candidate `n` fine. Plan-only fixes.
- lang:rust (sonnet) approve, 39k, 12 s: two low notes, no change.
- Delta after the rebase onto t30: lang:rust approve; implementation-review approve-with-changes, the expected scratch-run line corrected to `excluded 2`.

## Decision log

- 2026-12-09 — test paths go into the `excluded` count rather than vanishing, so the closing line still accounts for every changed path.
- 2026-12-09 — the branch also carries `chore(adr): refresh the fleet pack` (`.adr/packs/decisions.pack`), the worktree-task Start step's refresh, outside Phase 1's files.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,tui,unix body-sha=23ecb3a12078 -->
