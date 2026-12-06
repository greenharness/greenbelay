---
status: done
branch: feat/features-block-in-review-brief
repos: [greenbelay]
adrs: [ADR-0093]
ticket: decisions:feature-map/t19-drift-block-plan
plan-id: p-01M95XFCH00QRP1JRJBM63FEFR
---
# A "Features for the changed paths" block in the review brief

## Review panel

📄 Full reviews: docs/plans/2026-12-06-features-block-in-review-brief.reviews.md
👉 **Decide:** four items under Design: `unmapped` covers product code only, a greencrag failure degrades instead of failing, bytes/4 as the token measure, and the rollback thresholds.
📍 greenbelay · 2 phases · 1 PR · next: Phase 1 once approved. Panel: architect, backend, lang:rust, po, tui, unix (sonnet-5-5); codex skipped.
**Changed by review:** paths go to greencrag on stdin with `-z`; one deadline and per-cause degrade notices; Phase 2 is a real-binary gate with rollback measures.
**Verdicts:** round 1, 6 approve-with-changes (26 accepted, 2 rejected); round 2, 6 approve-with-changes, then backend approve on the final body; 14 carried; words 1071 → 1304 (×1.22); remove 0, merge 0.

## Picture

```
 review-brief build
   |
   |-- decisions block  --> greentopo relevant / resolve   (exists)
   |
   `-- features block   (new, only when <repo>/features/ exists)
         |
         |-- git diff -z --name-only  --> changed paths (once, shared)
         |-- greencrag for --json     --> features + unmatched paths
         |-- greencrag show --json    --> governed_by, Rules, Scenarios
         `-- greencrag absent or failing --> "unverifiable" + notice
```

The new block sits after the decisions block in `build`, reads greencrag only when `features/` exists, and degrades to `unverifiable` instead of failing the brief.

## Goal

`greenbelay review-brief` carries, after the decisions block, a `# Features for the changed paths` block built from greencrag 0.1.0's `for --json`, so implementation-review can class drift against a repository's `features/` (t18 layout, t05 authority order, t07 seat). A repository with no `features/` sees no change.

## Non-goals

- Any change to the push hook, the verdict format or what blocks a push: the block's lead tells the reviewer that `neither-right` and `unverifiable` are `rework`-level, and the existing review gate acts on that as on any `rework` (Phase 2 confirms it by reading).
- Building or linting `features/` (greencrag's), the `## Features` plan section and the sync counter (t06).
- A glob matcher in greenbelay: matching is greencrag's `for`.
- Cross-repo `see:` edges, and Scenario trigger/outcome text (names only here; a follow-up on t07, since it needs test files read).
- The delta brief (`request.interdiff`), which returns before the blocks.

## Design

- **Binary.** greencrag 0.1.0 shipped 2026-12-06, so no git pin. `GREENBELAY_GREENCRAG` (a program path, registered through `env_var!` in greenbelay-guard `names.rs` if the macro needs it) wins over `PATH`; one that cannot be run is a failure, not "not installed", and the notice names the path. `no_greentopo_on_path` becomes `no_program_on_path(name)`.
- **New module** `crates/greenbelay-process/src/features_block.rs`, modelled on `candidates_block.rs`: `features(repo, paths) -> FeaturesBlock { text, notice }`, appended by `build` right after the decisions call (`:699-700`), in its own arm so it does not depend on greentopo. Built only when `<repo>/features/` is a directory; otherwise no block, no notice, and the brief is byte-identical.
- **Changed paths.** One helper, `git diff --no-renames --name-only -z` (the form at `:1192`; the plain form at `:877` quotes odd names and drops the old name of a rename), computed once and passed to both blocks. This changes the decisions block's input too: a renamed-file test covers it. A git failure stays `BriefError::Repository`.
- **Matching.** `greencrag -C <repo> for --json -z --stdin`, the paths NUL-separated on stdin: nothing in argv can read as a flag, and no batching is needed. `run_bounded_for` gains a stdin-bytes variant: stdin is written from its own thread while stdout and stderr are drained, then closed; `BrokenPipe` means the child exited early (its exit status and stderr become the cause); the deadline kills, waits and joins the threads; errors name the command, never the stdin bytes. A test feeds over 64 KiB to a fake that exits 2 without reading, and another to one that sleeps without reading: both must degrade within the deadline. Phase 2 confirms `--stdin -z` on the real binary. Read `schema == "greencrag.for/1"`.
- **Per feature** (cap 8, id order): `greencrag show <id> --json` (`greencrag.show/1`) gives `governed_by`, Rules and Scenario names, laid out as t18 gives them. Past 8 features or 2,000 tokens (bytes/4, a constant) the rest appear as ids only, and the block says so. A failed or late `show` renders that feature as id-only plus a gap line.
- **One deadline** (10 s, a constant) covers `for` and every `show`. The runner kills and waits for the child at the deadline; a test uses a sleeping fake. The module checks the exit status itself, since `run_bounded_for` returns Ok on any exit (a fake that exits 1 with valid JSON degrades).
- **Unmapped.** `unmapped: <path>` per `unmatched_paths` entry, cap 20, then a count. Paths under `docs/`, `changes/` and `.adr/` (one prefix `const`, test included) are left out of that count and of the degrade text alike; it moves into greencrag if `for` grows an ignore setting.
- **Closing line.** `Matched <m> features (cap 8); unmapped <u>; excluded <x>; feature map: ok|unverifiable (<cause>).` `m` is the size of the merged id set; `skipped` files follow as `skipped feature files: <file: reason>`.
- **Lead** (about 350 tokens, a `const`): the t05 table, authority order, redesign test, which classes block (`neither-right`, `unverifiable` as `rework`; the rest advise), and the finding lines: `Drift: <n> findings, <k> root decisions`, then `drift | <class> | <authority> | <feature or path> | <reason>`, grouped by root decision.
- **Degrading** (ADR-0093: say the gap, class `unverifiable`). The block is present with the lead and one line, `drift | unverifiable | … | all changed paths | <reason>`, not one per path. One stderr notice per brief, on one line: greencrag's stderr is captured, control characters stripped, cut to 200 bytes, each cause its own string (not installed, unrunnable override, exit code, timeout, bad JSON, unknown schema), ending "Put greencrag on PATH or set GREENBELAY_GREENCRAG=<path>, then rerun `greenbelay review-brief`." A greencrag failure never fails the brief, unlike greentopo's `?` into `BriefError`. `for` exits 0 for any answer, so a non-zero exit is a failure, not "no match".
- **Decisions for the person:**
  1. `unmapped:` covers product code only (the excluded prefixes): t18 left it open; recommended, since those paths have no feature by design.
  2. A greencrag failure degrades instead of failing the brief: recommended, per ADR-0093's "optional part". Consequence: `unverifiable` is `rework`-level, so a greencrag timeout holds a PR with no person in the loop.
  3. The token measure is bytes/4: greenbelay has no tokenizer, and the cap is a guard.
  4. The rollback thresholds under Verification are proposals.

## Phases

- [x] Phase 1 — `features_block.rs` (binary lookup, stdin `for`, `show`, render, degrade), the shared changed-paths helper and the wiring in `review_brief.rs`, the `names.rs` registration; unit tests in the module and end-to-end tests in `tests/review_brief.rs` with a fake `greencrag` script, as `BRIEF_GREENTOPO` fakes greentopo (`:40`, `:209`).
- [x] Phase 2 — a gate before the PR opens: the real binary on relais PR #717 (t18's example). Pass when `work-programme-tickets` shows its 5 matched paths, the unmapped count is the expected one after the exclusion (state it from the run), the block is within 2,000 tokens, and a `rework` verdict is seen to hold a push (read the push check). The measured size goes back to t07's figures, and re-tunes the size and deadline constants in `crates/greenbelay-process/src/features_block.rs` if the block is over the cap.

## Verification

- `cargo test -p greenbelay-process features_block` and `cargo test --test review_brief features`: with `features/` and a fake greencrag the block follows the decisions block, with matched features, unmapped lines and counts; with no `features/` the brief is byte-identical to today's; absent, unrunnable, failing, hanging or wrong-schema greencrag gives `unverifiable` and a notice, and the brief still builds; over 8 features or 20 unmapped gives ids-only / a count; a path with a space, a newline or a leading `-`, and a renamed file, reach greencrag intact.
- Real binary: `brew install fredericrous/tap/greencrag`, then `greenbelay review-brief` in a relais checkout at the PR #717 range (Phase 2). In this repository, with no `features/`, the output is unchanged.
- After release (feeds t10): record block tokens per relais PR, the share of degraded briefs, and a hand-sampled false-positive rate over 20 drift findings. Pull the block call if median tokens exceed 2,000, degraded briefs exceed 10% in week one, or false positives exceed 30%.

## Code review

- greenbelay: backend, lang:rust, unix, architect (tui left out: no new flag or command; unix seated for the stdin subprocess; architect seated because the change consumes greencrag's published `greencrag.for/1` and `greencrag.show/1`)

Your steps: decide the four items above; install greencrag (`brew install fredericrous/tap/greencrag`) before Phase 2.

<!-- panel: repos=greenbelay adds=contract reviewers=architect,backend,lang:rust,po,tui,unix body-sha=06678f8ce319 -->

## Phase 2 result (2026-12-06)

Real greencrag 0.1.0 and the built greenbelay on relais PR #717 (merge `38537ef59`, base its first parent), `--stdin -z` confirmed:
- 25 changed paths; 8 excluded (`.adr/`, `changes/`, `docs/`) as stated before the run (2 + 1 + 5); 17 left; 10 `unmapped:`, so 7 matched. `work-programme-tickets` owns 5 of them (`programme/claim.rs`, `claim/rules.rs`, `claim/store.rs`, `cli/programme.rs`, `hooks/programme.ts`); `run-a-task-verified` and `watch-a-run` one each. The block lists each feature's `matched_code` entries from greencrag, which gave 3 for it, so the five paths show as three `code:` entries.
- Block: 5,731 bytes, about 1,433 tokens (bytes/4), under the 2,000 cap. Brief wall time 1.8 s with the block, 1.7 s with greencrag absent (degraded).
- A `rework` holding a push: read at `implementation_review.rs` (`hold_side_reworks`) and seen in `cargo test --test implementation_review rework`, 7 passed (`a_session_rework_blocks_a_filed_pass`, `the_verdict_is_read_and_a_rework_is_not_a_pass_until_a_delta_says_so`, and the others).
- No constant changed.
- Repository with no `features/`: `review-brief` here prints no features block (a test compares a brief with and without greencrag). The decisions block's input now comes from `git diff --no-renames --name-only -z`, so a brief with a renamed or oddly named file differs from the old binary's by design; the test covers it.
