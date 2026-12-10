---
status: done
branch: prog/feature-map/t25-sync-hook-counting
repos: [greenbelay]
adrs: [ADR-0093, ADR-0099]
ticket: decisions:feature-map/t25-sync-hook-counting
plan-id: p-01M9EEDXR7FDR03WQYVGHDFJ5F
---
# Features sync is counted

## Review panel

👉 **Decide:** none — approve if journalling one line per push, read per branch by a tested awk recipe, is the right count for t06.
📍 greenbelay · 2 phases · 1 release · next: Phase 1. Panel: architect, backend, lang:rust, po, tui, unix (sonnet-5-5); ⚠ codex: usage limit until 2026-12-10, not relaunched.
**Changed by review:** `explain` claim replaced by a tested awk recipe; replay sets origin/main to each PR's base; `ls-tree`, 5 s deadline, HEAD check.
**Verdicts:** round 2: 2 approve, 4 approve-with-changes; 7 carried; words 948 → 1282 (×1.35, mostly corrected statements; kept by the agent); remove 0, merge 0.
Carried into implementation: label the picture's degraded causes; journal the timeout cause; the awk recipe takes the journal path as an argument; document `GREENBELAY_PROBE` (it exists: `journal.rs:413`) on the doc page; the post-release probe uses the brew-installed binary.
📄 Full reviews: [2026-12-09-features-sync-counted.reviews.md](2026-12-09-features-sync-counted.reviews.md)

## Picture

```
 git push / amont land  (push_target::find, resolve_for)
        |
        v
 branch target: merge-base(origin default, src)..src
        |
        +-- no features/ at src ---------------> silent (declined)
        |
        +-- a changed path under features/ ----> journal outcome=synced
        |
        +-- product paths (docs/, changes/, .adr/, tests, plans dropped)
                 |
                 v
           greencrag for  --(degraded, 5 s, src != HEAD)--> journal outcome=unverifiable
                 |
          no feature owns any --------------> journal outcome=unowned
                 |
          features own code, no features/ change
                 v
   features-unsynced fires: observe -> journal "watched" (prints nothing)
   excerpt: repo=<r> branch=<b> tree=<id> features=<a,b> paths=<n owned>
```

A push of a branch in a repository with `features/` ends in one of four journal outcomes, or no line when it keeps no map; only code owned by a feature with no `features/` change is counted as unsynced.

## Goal

ADR-0093 (t06) decided a greenbelay hook that counts pull requests changing
code under a feature's `code:` glob with no `features/` change: observe only,
to move to advise after two weeks of relais PRs if fewer than 1 in 4 flagged
PRs are then called `aligned`, never deny. The decisions t25 ticket found it
was never built: none of greenbelay 6.28.0's 66 rules touch features, and no
plan holds it. The t10 pilot measure says it would have flagged relais #755,
#758, #759 and #760. This plan builds it as the rule `features-unsynced`.

The rule is a feature ADR-0093 decided, not a fix aimed at a counted mistake, so `harness.change-targets-a-counted-cause` (ADR-0079) exempts it; its own measure is t06's graduation rate, read from this journal.

## Non-goals

- Advise or deny. The rule ships at `observe`; its ceiling is `advise`, and
  graduation is a later decision read from the journal.
- Telling the author anything at the default stance, or reading reviews: the false-positive rate is
  computed later by joining this journal with the implementation reviews'
  `drift |` lines, not by this rule.
- Changing the features block, greencrag, or the `is_excluded` set.
- Counting per PR inside the hook: one line per push; a PR is the branch.
  When the journal is read, the latest line per repository and branch wins:
  a `watched` push followed by a `synced` push counts as synced. The rate's
  denominator is the branches whose latest line is `watched` or `synced`;
  `unowned` (no feature owns a changed product path) is outside it.

## Behaviour

- On a `git push` or `amont land` of a branch (not to `main`/`master`, not a
  dry run), in a repository whose pushed commit has a `features/` tree:
  - when the branch (merge-base with the remote's default branch .. the
    pushed commit) changes any path under `features/`: one journal line,
    outcome `synced`, excerpt `branch=<b> tree=<id12>`;
  - when it changes none, and greencrag's `for` names at least one feature
    owning a changed product path: the rule fires. At `observe` (the default)
    nothing is printed; the hook journals it `watched` with excerpt
    `repo=<r> branch=<b> tree=<id12> features=<id,id> paths=<n>` (features
    sorted, at most 8 named then `+N`; `<n>` the changed paths a feature
    owns); every branch of a push gets its own line;
  - when no feature owns a changed product path: one journal line, outcome
    `unowned` (so a branch whose owned change was reverted stops counting
    as `watched`);
  - when greencrag cannot answer, or the pushed commit is not the checkout's
    `HEAD` (greencrag reads the working tree's map): one journal line,
    outcome `unverifiable`, with the one-line cause; never a hold. The
    greencrag call has a 5 s deadline and is killed past it (the features
    block's runner); every outcome lets the push through.
- Product paths: changed paths minus what the features block already
  excludes (`docs/` including `docs/plans/`, `changes/`, `.adr/`, test paths).
- A repository with no `features/` at the pushed commit: silent, no line, no
  greencrag call.
- At `advise` (by `git config greenbelay.features-unsynced.stance advise`),
  the author reads plain text: `<n> changed paths belong to features <a>, <b>
  (+<m> more) and no file under features/ changed.`, then: add a `## Features`
  delta to the plan and change the feature file, or leave it if the change is
  aligned. `deny` is clamped to `advise` (`max_stance: Advise`).
- Stance: the existing resolver (default, then `greenbelay.stance`, then
  `greenbelay.features-unsynced.stance`, capped at `advise`; `GREENBELAY_OFF`
  clamps to observe). There is no stance below `observe`: retiring the rule
  is a release that removes it; lines already written stay.

## Design

- New module `crates/greenbelay-process/src/features_sync.rs` with `RULE`
  (`id: "features-unsynced"`, `default_stance: Observe`, `max_stance:
  Advise`, `irreversible: false`), `examine` on the push shape as
  `push_browser_check` does (dry runs and pushes to the default branch
  skipped), and `confirm` that resolves with `push_target::resolve_for`,
  walks the `Kind::Branch` targets, and returns `Confirmed::YesSaying` with
  the excerpt above, `ceiling: Some(Stance::Advise)`.
- Base: `crate::implementation_review::default_base(repo, "origin")`, then
  `git merge-base <base> <src>`; changed paths by `git diff --no-renames
  --name-only -z <mb>..<src>`. A base or merge-base that cannot be read
  journals `unverifiable` and declines.
- `features/` at the pushed commit: `git ls-tree -d --name-only <src> features`;
  empty output on exit 0 is absent (silent, no greencrag call), a non-zero exit
  journals `unverifiable`.
- `features_block` gains `pub(crate) fn product_paths(paths)` (the
  `is_excluded` filter) and `pub(crate) fn owners(repo, paths, limit) ->
  Result<Owners, Degrade>`: one `greencrag for` call through the existing
  `program()`/`call()`/`parse()`, returning the sorted feature ids and the
  count of owned paths (the paths minus `unmatched_paths`). No second glob
  matcher.
- Registered everywhere `push-browser-check` is: `src/rule_table.rs` (after
  `push-browser-check`), `corpus.rs` with a `features-unsynced.cases` file,
  `rollup.rs` (`Tool::Bash`), `docs/rules.md`, `docs/stances.md`, a
  `docs/features-unsynced.md` page in `docs/SUMMARY.md`, and a changelog
  fragment.
- Reading the count, for the ticket and t26: `greenbelay explain` replays
  transcripts and does not read the journal, so `docs/features-unsynced.md`
  gives one `awk` command over `~/.claude/greenbelay/journal.log*` that prints
  one `<repo> <branch> <latest outcome>` line per branch on stdout (empty when
  there is none), and `tests/features_sync.rs` runs that exact command on a
  synthetic journal (watched then synced on one branch, watched alone,
  unverifiable, a `t25-probe` line excluded) and checks the lines.

## Phases

- [x] Phase 1 — the rule: `crates/greenbelay-process/src/features_sync.rs`, `crates/greenbelay-process/src/features_block.rs`, `crates/greenbelay-process/src/lib.rs`, `src/rule_table.rs`, `crates/greenbelay-guard/src/corpus.rs`, `crates/greenbelay-guard/tests/corpus/features-unsynced.cases`, `crates/greenbelay-guard/src/rollup.rs`, `docs/features-unsynced.md`, `docs/rules.md`, `docs/stances.md`, `docs/SUMMARY.md`, `CHANGELOG.md`, `tests/features_sync.rs`
- [x] Phase 2 — release after the merge (`tag-release`, the next version after the open 6.29.0): `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`; then `brew upgrade greenbelay`, and the observe window's start written into the decisions t25 Resolution.

## Verification

- `cargo test -p greenbelay-process features_sync` and `cargo test --test features_sync` pass: the examine cases (push, `amont land`, dry run, push to main not examined), and an integration test with a scratch repository and a stub greencrag (`GREENBELAY_GREENCRAG`) for each outcome: fires with the excerpt, `synced`, no `features/` silent, no owner `unowned`, greencrag failing `unverifiable`.
- Replay on relais history: for each of #755, #758, #759, #760 (expected: fires), #764 (expected: `synced`) and #749, #756 (expected: `unowned`), in a scratch clone of relais whose `refs/remotes/origin/main` is set to the PR's `baseRefOid` and whose checkout is the PR's `headRefOid` (fetched from `refs/pull/<n>/head`; a merged head is an ancestor of today's main, so the real base would give an empty diff), run `GREENBELAY_PROBE=1 <built greenbelay> check --explain 'git push origin HEAD:refs/heads/t25-probe' --cwd <clone>` with the installed greencrag (version recorded) and read stdout: `features-unsynced` with its reason, or `not confirmed: <why>`. `GREENBELAY_PROBE` keeps every probe line out of the live journal (a test checks a `check` run with it leaves the journal unchanged); the time of each run is recorded as the rule's added push latency.
- A unit test: `deny` configured for the rule resolves to `advise`.
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`, and the commit gate pass.
  Observed (Phase 1, tree `68802123f3cf`):
  - `cargo test --test features_sync`: 13 passed (counted then synced; no map; a file named `features`; unowned; revert ends `unowned`; non-HEAD push `unverifiable`; two branches both `watched`; greencrag past its 5 s deadline `unverifiable` in under 20 s; failing greencrag `unverifiable` with its cause; advise text and deny capped; `GREENBELAY_PROBE` check leaves the journal byte-identical; the recipe keeps the latest line per branch across rotated files and drops `unconfirmed` and `t25-probe` lines; the doc carries the recipe word for word).
  - `cargo test -p greenbelay-process features_`: 37 passed (examine cases, `deny` resolves to `advise`, naming and advice wording). greenbelay-guard 1042 passed (the new corpus file included); bin 39 passed (the rule table, 62 rules, `features-unsynced` after `push-browser-check`). Clippy and `cargo fmt --check` clean; the commit gate passed 28 checks on both commits.
  - Replay with greencrag 0.1.0, the built binary and `GREENBELAY_PROBE=1`: #755 fires (11 owned paths; set-up-relais, work-programme-tickets), #758 fires (20; replay-a-task, run-a-task-verified, work-programme-tickets), #759 fires (7; work-programme-tickets), #760 fires (8; work-programme-tickets), #764 `synced`, #749 and #756 `unowned`. Expected and actual agree on all seven. Each `check` took 1.06–1.67 s (median 1.33 s), every rule included.
- After the release and `brew upgrade greenbelay` (Phase 2): one real `git push` from a scratch repository with a `features/` map and a local bare remote journals one `watched` line, and a second push adding a `features/` change journals `synced`. Over the first 50 lines of the window, `unverifiable` stays at most 1 in 5 and the replay's added time at most 2 s median; past either, the rule is fixed before the window counts.
  Observed (Phase 2): v6.30.0 released (Release run 48465035832 `success`, eight assets with `SHA256SUMS`), `brew upgrade greenbelay` 6.29.0 → 6.30.0 at 2026-12-10T03:40:01Z, the observe window's start. In `/tmp/t25-probe/t25-probe-work` (feature `tick-work` owns `src/`, a local bare remote), `git push origin test/t25-probe` of a code-only commit journalled `F 1796874044 features-unsynced observe watched … repo=t25-probe-work branch=test/t25-probe tree=b8a9b9b87e01 features=tick-work paths=1`; a second push adding a `features/tick-work.md` change journalled `F 1796874059 features-unsynced - synced - t25-probe-work - arm=live repo=t25-probe-work branch=test/t25-probe tree=f492a7b1feb0`, and the count recipe printed `t25-probe-work test/t25-probe synced`. The 50-line gate is owned by the decisions feature-map t25 Resolution, which carries the same text: the agent reads it on request, once the journal holds 50 `features-unsynced` lines after 2026-12-10T03:40:01Z, and no later than the two-week graduation read (2026-12-24). Past 1 `unverifiable` in 5, or a median added time over 2 s, a greenbelay fix ships first and the window restarts at that release's `brew upgrade`.

## Code review

- greenbelay: backend, lang:rust, architect (unix and tui left out: no flag, subcommand or output format changes; the rule prints nothing at its default stance)

## Implementation review

- implementation-review (opus) approve-with-changes, then Delta approve-with-changes (70k + 58k): advise wording and owned-path count fixed; the Delta's plan-only items (the `unowned` outcome, Phase 1 tick, observations) are in this commit.
- backend (sonnet) approve-with-changes, Delta approve (58k + 28k): every branch counted, `unowned` for reverts, two more `unverifiable` tests; git calls unbounded and a same-second rotation tie kept deliberate.
- lang:rust (sonnet) approve-with-changes, Delta approve-with-changes (37k + 26k): typed errors and outcomes, byte paths, one join helper; three lows on the Delta carried (lossy view only for `is_excluded`, a type split, an invariant note).
- architect (sonnet) approve-with-changes, Delta approve (53k + 27k): journal writes moved to `confirm`; `GREENBELAY_PROBE` exists (`journal.rs:413`), helper coupling and two greencrag call sites kept deliberate.

## Decision log

- 2026-12-10 — the plan named `changes/` for the release note; the repository has no `changes/` directory, so the note went under `CHANGELOG.md`'s `## Unreleased`.
- 2026-12-10 — `unowned` is journalled (backend round-1 finding 2): without it, a branch whose owned change was reverted kept `watched` as its latest line. It is outside the graduation rate's denominator.
- 2026-12-10 — at `advise` the hook journals the first unsynced branch as `advised`, not `watched`; when the rule graduates, the count recipe must read `advised` as flagged too. Nothing to change while it observes.
- 2026-12-10 — Codex's final plan review did not run: its usage limit lasts until 2026-12-10 16:05.

- 2026-12-10 — Windows CI could not compile `tests/features_sync.rs` (the `sh` stub is made executable with a Unix mode): the file is gated `#![cfg(unix)]` like `tests/sigpipe.rs` (#438, 4a4ebc7a); the rule's unit tests still run on Windows. All four seats approved the delta.

<!-- panel: repos=greenbelay adds=contract reviewers=architect,backend,lang:rust,po,tui,unix body-sha=45e0b89008f5 -->
