---
status: done
branch: prog/feature-map/t22-review-reads-the-block
repos: [greenbelay, skills, decisions]
adrs: [ADR-0093, ADR-0099]
ticket: decisions:feature-map/t22-review-reads-the-block
plan-id: p-01M9DCWFG44BFK582BAK529HS8
---
# Review reads the drift block

## Review panel

👉 **Decide:** none — approve if a once-per-tree hold on a missing `Drift:` line costs at most one review round.
📍 greenbelay, skills, decisions · 5 phases · 3 releases · next: Phase 1. Panel: backend, lang:rust, tui, unix, architect, po (sonnet), codex.
**Changed by review:** a once-per-tree escape from the hold; ADR-0099 lands before the release; a Delta's drift lines class the whole branch.
**Verdicts:** 6 approve-with-changes, codex approve-with-changes; 19 carried; words 1667 → 2378 (×1.43); remove 0, merge 0.
📄 Full reviews: [2026-12-09-review-reads-the-drift-block.reviews.md](2026-12-09-review-reads-the-drift-block.reviews.md)

## Picture

```
 today                             after this plan
 -----                             ---------------
 brief: header                     brief: header (TREE, RULES, CANDIDATES)
        ## Plan, Verification            # Features for the changed paths
        ## Diff (up to 60 KB)            ## Plan, Verification
        # Code rules, decisions          ## Diff, rules, decisions
        # Features (line ~1751)
 delta: no features block          delta: header, # Features (whole branch)
 push:  Drift: line never checked  push:  repo has features/ and the
                                          approving result has no Drift:
                                          line -> held, drift-checked noted
```

The block moves from the brief's tail to just under its header, delta briefs carry it too, and a pass with no `Drift:` line no longer goes through in a repository with a feature map.

## Goal

The t10 pilot count found the features block placed where reviews do not read it, and missing from delta rounds. It also found that reviews which did read it did not print the `Drift:` line its lead asks for. Two of the 9 reviewed PRs printed it. On relais PR #765 the block sat at line 1751 of the brief. #755's final rounds and most delta rounds carried no block.

After this plan:

- the block sits near the top of every brief, delta briefs included;
- the implementation-review agent's contract requires the `Drift:` line;
- the push check holds a pass whose result lacks the line in a repository with a feature map.

## Non-goals

- `unmapped` leaving out test paths (t23, its own ticket).
- relais `features/` Scenarios (t24) and the sync hook (t25).
- What a profile reviewer prints. Profile briefs keep the block where this plan moves it, as context. Nothing requires a `Drift:` line from them.
- Changing the block's content, its lead text, its caps or greencrag.
- Bumping grh's pinned skills release. The agent file reaches this machine by the install step below; grh's pin follows its own release cadence.

## Code review

- greenbelay: backend, lang:rust (unix and tui left out: no command, flag or exit code changes, only the order of a brief's sections and one new hold reason; architect left out: no module, crate or cross-repository contract is added, the agent contract's change is reviewed in the plan panel)
- skills: none — markdown only
- decisions: none — markdown only

## Behaviour

**Placement: `review_brief.rs`.**

- The full brief and the `--profile` brief emit the features block directly after the header lines and before `## Plan`. The header lines are the TREE block, the RULES line, the CANDIDATES block and the `Profile:` line. The CANDIDATES block lists one line per candidate.
- The changed paths are still those of `merge_base..HEAD`. `changed_names` is computed before the block when either the code rules or the feature map apply, as today; the `notices` list is declared before it, since the block's notice joins it. The interdiff brief calls `changed_names(merge_base..HEAD)` itself, one more git call, only when the feature map applies.
- The block keeps its `# Features for the changed paths` heading and its content byte for byte. Only its position changes.
- `--interdiff` delta briefs gain the same block, at the same position. It is computed over the whole branch (`merge_base..HEAD`), not over the interdiff range, because drift is classed per PR.
- This one change covers rebase rounds as well, since a rebase delta is an interdiff brief.
- The greencrag call is the existing one, with its 10 s deadline: on an interdiff brief too, a timeout or failure degrades the block to `unverifiable` with a stderr notice and never fails the command.
- A repository with no `features/` directory sees no change in either brief.
- An inline brief still keeps its header readable by the hook. The block starts with a `#` heading, so it comes after the header lines, never between them.

**Push check: `implementation_review.rs`.**

- A `Review` gains `drift: Option<DriftLine>`, read from the result. `DriftLine` is `{ findings: u32, roots: u32 }`, taken from the first line of the form `Drift: <n> findings, <k> root decisions`.
- The parse is tolerant like `verdict_of`. It accepts surrounding `*`, `` ` `` or `_`, a leading `-`, `>` or spaces, and either case. It accepts singular forms (`1 finding`, `1 root decision`).
- The line is matched only at line start, after stripping leading `*`, `` ` ``, `_`, `-` and spaces; a prose mention of `Drift:` mid-line is not a drift line.
- Both numbers must be digits. A result that echoes the lead's `<n>` template literally has no drift line.
- Resumed Delta rounds (`SendMessage`) are reviews of their own, and their result is read the same way.
- The line is owed when the pushed commit has a feature map. That means the pushed tree contains `features/` (`git ls-tree <pushed> features/` is not empty; an empty or untracked directory does not owe it): the brief then always carried the block, degraded or not. The rule is keyed on the repository, not on the prompt, because the brief usually travels by path and the prompt never shows it.
- When the line is owed and the transcript's matching review approves the tree but has no drift line, the push is held. The hold is `Judged::Say`, with no pass remembered:

  > the implementation review of <repo> tree <short> has no Drift line, which a repository with a feature map owes.
  > Run the review again (a Delta is enough: its drift lines class the whole branch). Its result must carry a line such as `Drift: 0 findings, 0 root decisions`, with the review's own counts in place of the zeros, then one `drift |` line per finding.
  > If the reviewer's agent file predates this check, install the current implementation-review.md from the skills repository first.

  It is the same kind of hold as an unreadable `Verdict:` line, with the same hook outcome (exit code and JSON shape); a test asserts that outcome, not only the message (unix). The check sits in the `Some(v)` arm, before the first `remember(` call, and applies to `Approve` and `ApproveWithChanges` only; a test asserts no pass is filed after the hold (lang:rust). A `Rework` already holds and journals nothing new.
- The hold is once per tree. When the latest review of the tree lacks the line and an earlier review of the same tree in the transcript lacked it too, the push passes and `drift-checked` journals `drift=missing`. So a reviewer on an old contract costs one Delta round, never a push held for good.
- Every transcript-judged review of an owed repository journals `drift-checked` with `tree=<short> drift=<n>/<k>` or `drift=missing`. t26's recount then reads the journal instead of scraping transcripts. A repository that is not owed journals nothing new. The entry is one line written with a single append; a failed journal write never changes the hook's decision.
- Passes carried by patch or remembered from earlier rounds are not re-judged. They were passes when recorded.

**Agent contract: skills `parts/workflow/agents/implementation-review.md`.**

- The prompt-contents paragraph names the `# Features for the changed paths` block. It sits near the brief's top whenever the repository has a feature map.
- The Output section adds the drift lines after `Candidates:`. They are a `Drift: <n> findings, <k> root decisions` line, then one `drift | <class> | <authority> | <feature id or path> | <reason>` line per finding, classified as the block's lead says. The reason is one line, at most 100 characters, with no `|`.
- The drift lines are required whenever the brief carries the block, a degraded (`unverifiable`) one included, and on a Delta round too. On a Delta the drift lines still class the whole branch (`merge_base..HEAD`), findings the Delta left unchanged included: they are the one exception to answering only what changed, and the interdiff brief's header says so beside the block. `Drift: 0 findings, 0 root decisions` is the line only when every path is aligned.
- The 350-word cap does not count them, as it does not count `Candidates:`.
- The push check holds a result without the line.

## Phases

- [x] Phase 1 — placement and the delta block: `crates/greenbelay-process/src/review_brief.rs`, `tests/review_brief.rs`
- [x] Phase 2 — the drift line in the push check: `crates/greenbelay-process/src/implementation_review.rs`, `tests/implementation_review.rs`, `CHANGELOG.md` (`## Unreleased`; greenbelay has no `changes/`)
- [x] Phase 3 — the agent contract, in skills: `parts/workflow/agents/implementation-review.md`. Merge it, then install the merged file to `~/.claude/agents/implementation-review.md` by writing a temp file in that directory and renaming it over the target (never a bare `cp`), and check its sha matches the merged file before the greenbelay release. A release that holds before the contract is installed would hold relais pushes on reviewers that were never told, and the hold repeats on every machine whose agent file is old; release only once it is installed wherever relais pushes run.
- [x] Phase 4 — release greenbelay through `tag-release` (its release PR edits `CHANGELOG.md` and `Cargo.toml`), then `brew upgrade greenbelay` on this machine. Shipped as greenbelay 6.29.0 (#436) and installed here.
- [x] Phase 5 — decisions: `docs/adr/0099-the-review-reads-the-drift-block-first.md` replaces `harness.feature-map` (ADR-0093) with its choice restated whole and three clauses changed (the third: the output is the `Drift:` summary after `Candidates:`, then one `drift |` line per finding grouped by root decision, replacing "one line per root decision at the end of Findings"): the block sits after the brief's header lines, delta briefs included, instead of "after the decisions block"; and a result without the `Drift:` line is a format failure the implementation-review push check holds as it holds a result with no verdict, once per tree. `docs/adr/HEADS.md` regenerated (`greentopo heads --write`). It merges before Phase 4's release, in its own PR on `prog/feature-map/t22-review-reads-the-block`, so the corpus never contradicts a shipped hold; the ticket's Resolution follows in the closing PR.

## Decision log

- 2026-12-09 — Hold, not journal, on a missing line. The ticket says "requires" and "a format failure". An unreadable verdict already holds. t10's measure is that every review reading the block prints the line, and a journal-only check does not get there. The cost is one Delta round on a relais push whose reviewer forgot.
- 2026-12-09 — The hold is once per tree (backend, tui, unix and lang:rust all asked for an exit): a second review of the same tree without the line passes, journalled `drift=missing`. Options were none, once per tree, or an environment variable; once per tree costs one round and needs no flag. decided-by: agent (ADR-0080).
- 2026-12-09 — The line is owed when the repository has `features/`, not when the prompt shows the block. #755's final rounds lost the block for an unknown reason, and a prompt-keyed check would pass exactly that case silently.
- 2026-12-09 — ADR-0093 says the block is built "after the decisions block", and its reasons reject "a hook that denies" drift. This plan moves the block, and holds a missing line as a format failure (not a drift class). ADR-0099 replaces the key with both clauses restated, so the corpus says what greenbelay does.
- 2026-12-09 — The block is placed before `## Plan`, not before the CANDIDATES block. The hook reads the header only up to the first heading, so a heading above CANDIDATES would end the header of an inline brief.
- 2026-12-09 — Phase 2's release note went under `CHANGELOG.md`'s `## Unreleased`: greenbelay has no `changes/` fragments directory, and every recent note sits there.
- 2026-12-09 — The seeded-drift pilot was not run. The #755 brief already carries real drift that t10 found by hand (`programme drive`/`tick` against work-programme-tickets, `install --watcher` against set-up-relais); the pilot review classed it unprompted, which tests detection on drift nobody planted. A stale Scenario seeded by hand would add one agent run and test the same path.
- 2026-12-09 — `drift-checked` journals an `outcome=held|passed` field beside `drift=`, so t26 counts holds and escape passes from one line. The hook runs per push attempt, so a tree held twice journals two `held` lines.
- 2026-12-09 — Implementation review round 1: `push_features` now returns its block (`features_section`) instead of writing through `&mut`; a delta brief whose branch paths git cannot list leaves the block out with a notice instead of failing; profile deltas carry the block without the whole-branch note; `Drift: -1` no longer parses as 1.

## Measure and rollback

- t26 recounts the next 20 relais PRs from the `drift-checked` journal: the share of approving reviews with a `Drift:` line (target: all), the holds and the `drift=missing` passes; unfound real drift (at most 1) and wrong findings (under 1 in 4) are counted by hand, as t10 did.
- Roll back to journal-only (a release whose check journals and never holds) if more than 1 in 5 relais pushes is held for a missing line.

## Verification

- Phase 1, a unit test with 120 candidate lines and a 60-line Verification section: the `# Features for the changed paths` line is at an index under 200 → `features_sit_in_the_first_200_lines_beside_120_candidates_and_a_long_verification` passes.
- Phase 1, a unit test on an interdiff brief of a repository with `features/` and a fake greencrag: the brief contains the block, built from the whole branch's paths → `an_interdiff_brief_carries_the_block_built_from_the_whole_branch` passes: greencrag's stdin is `a.txt` and `b.txt`, and its `--profile backend` run carries the block without the whole-branch note.
- Phase 1, a unit test on a repository without `features/`: the brief has no features heading and greencrag never runs (the existing test); a `--profile` brief carries the block between `Profile:` and `## Plan` → `features_without_a_features_directory_the_brief_is_unchanged_and_greencrag_is_never_run` and `a_profile_brief_carries_the_block_between_its_profile_line_and_the_plan` pass.
- Phase 2: `Drift: 2 findings, 1 root decisions`, `**Drift:** 0 findings, 0 root decisions` and `Drift: 1 finding, 1 root decision` parse. `Drift: <n> findings, <k> root decisions` and a result with no such line do not → `a_drift_line_is_read_at_line_start_with_digits_only` passes (it also refuses `Drift: -1 …`, a mid-sentence mention and an overflowing count).
- Phase 2, a hook test with a transcript approve and no drift line, in a repository with `features/`: the push is held with the reason above, and no pass is remembered. With the line, the push passes and `drift-checked drift=2/1` is journalled. Without `features/`, nothing changes → `an_approve_without_a_drift_line_is_held_once_per_tree_in_a_mapped_repository`, `a_drift_line_passes_and_is_journalled_with_its_counts`, `an_unmapped_repository_owes_no_drift_line_and_an_untracked_map_is_not_a_map`, `an_earlier_rework_of_the_same_tree_does_not_count_toward_the_escape` and `a_rework_in_a_mapped_repository_is_held_as_before_and_journals_no_drift` pass; the hold asserts the hook's advise outcome through `advised()`.
- Phase 2, a hook test with a SendMessage-resumed Delta whose result has the line, for a tree whose round 1 lacked it: the push passes → `a_resumed_delta_with_a_drift_line_passes_its_tree` passes, journalling `drift=0/0 outcome=passed`.
- Phase 3: `cmp` of `~/.claude/agents/implementation-review.md` against the merged skills file prints nothing → observed: `cmp` silent, exit 0, after greenharness/skills#76 merged. Phase 4: `greenbelay --version` prints the released version after `brew upgrade` → not yet: Phase 4 runs after this PR merges. Phase 5: `greentopo heads --write` leaves `docs/adr/HEADS.md` unchanged on a second run, and resolving `harness.feature-map` returns ADR-0099 → observed in decisions#552: `greentopo heads --check` current on two runs, the pack current, and `greentopo resolve harness.feature-map` answers ADR-0099.
- Phase 2, a hook test where a second review of the same tree also lacks the line: the push passes and `drift=missing` is journalled → `an_approve_without_a_drift_line_is_held_once_per_tree_in_a_mapped_repository` passes (`drift=missing outcome=passed` on the second review); `the_escape_counts_only_reviews_of_the_same_tree` holds when the earlier review bound another tree.
- Piloted, in a detached worktree of relais at the merge of #755:
  - `greenbelay review-brief --base <parent>`; `grep -n '^# Features for the changed paths'` prints a line under 200 → observed: line 48 of 1365 (`## Plan` at 132, the decisions at 1232); the installed 6.28.0 put it at line 1280.
  - `--interdiff <an earlier commit>` carries the block, and its byte size is recorded against the same brief without it → observed: the block at line 48, the whole-branch note at 132; the brief is 13,372 bytes, the block about 4,885 of them.
  - An implementation-review agent launched on that brief with the new contract ends its result with a `Drift:` line → observed: `Drift: 9 findings, 2 root decisions`, with model-right `drift |` lines for `programme drive`/`tick` (work-programme-tickets) and `install --watcher` (set-up-relais); its unmapped lines for test paths are t23's scope.
  - Seeded drift: on a scratch copy of that worktree, one changed path's feature Scenario is made stale; the review's `Drift:` line reports at least 1 finding, and a `drift |` line names that path → not run: replaced by the known real drift above (Decision log).

## Implementation review

- Round 1, tree 014179c261fe: implementation-review (opus) approve-with-changes (1 blocking: `push_features` wrote through `&mut`; 1 medium: unrecorded observations; 3 low); backend approve-with-changes (4 low); lang:rust approve-with-changes (3 low). All fixed in `fix(review): answer the round-1 review`.
- Delta, tree 52fc16d239d1: implementation-review approve, backend approve, lang:rust approve; no new finding. Kept as they are: lang:rust's two style nits (`if let Some` over `is_some`, `then`/`flatten`) and backend's note that no test forces the interdiff git-error arm (one line).
- Rebase delta onto t30, tree 761926e9732d: all three approve; only CHANGELOG.md was resolved by hand.
- Full round after the rebase onto t23 and the fleet-pack refresh (the rule files changed), tree ab5eafc86b9e: implementation-review approve, lang:rust approve, backend approve-with-changes (3 low). Carried, not fixed: the brief keys the block on the working tree and the hook on the pushed commit, and the once-per-tree escape bounds a disagreement to one round; journalling `drift=unreadable` for a malformed line is left to t26's recount if it needs it; the hold message does not announce the escape, so that a reviewer prints the line instead of re-running without it. lang:rust's optional lows (a pure `DriftVerdict`, a named return for `features_section`, `pub(crate)` on `drift_of`) are kept as they are.
- t23 now counts test paths as `excluded`, so the pilot's unmapped test-path lines would be counted there on a fresh run.

<!-- panel: repos=greenbelay,skills,decisions adds=contract reviewers=backend,lang:rust,tui,unix,architect,po,codex body-sha=bce511a26b7b -->
