---
status: done
branch: prog/follow-ups/t91-wire-change-cause-check
repos: [greenbelay]
adrs: [ADR-0079]
ticket: greenbelay:follow-ups/t91-wire-change-cause-check
plan-id: p-01MAEFYH448C9SGKNRZ51260QV
---
# Wire change-cause into CI

## Review panel
👉 **Decide:** none — approve if a released, pinned binary run on each PR is enough, with no build.
📍 greenbelay · 3 phases · 1 release · next: Phase 0. Panel: backend, lang:python, platform, tui, unix (sonnet), codex.
**Changed by review:** release then download instead of a PR build; recount diffs from the PR head; explicit failure cases.
**Verdicts:** 5 approve-with-changes, then backend approve; codex approve-with-changes (2 high applied); carried findings listed in the reviews.
📄 Full reviews: [2026-12-22-wire-change-cause-check.reviews.md](2026-12-22-wire-change-cause-check.reviews.md)

## Picture
```
pull_request (opened, pushed, reopened, body edited)
   -> change-cause.yaml: greenbelay change-cause  -> red check on Refused

1st of the month (or by hand)
   -> change-cause-recount.yaml -> script over last month's merged PRs
   -> job summary: refused | exempt | exempt-by-type | named | not-harness
```

The first stops a harness fix that names no cause; the second counts what got through.

## Goal
A `fix` PR that changes a harness part of greenbelay and names neither
`Cause:`/`Target:` nor an exemption fails a CI check, so it cannot merge on
green (ADR-0079, `harness.change-targets-a-counted-cause`). A monthly run
reports how merged PRs were judged.

## Non-goals
- No change to the rule or the harness-path list (`is_harness_path`): ticket
  t92 is refactoring that matcher.
- No wiring in greengate: this ticket's `repos` is greenbelay. Left over.
- No push gate: a push carries no PR title or body.
- No judgement of whether a named cause is valid.
- No branch-protection change: merge-when-green already waits for every check.

## Code review
- greenbelay: backend, lang:python, platform, unix

## The false-positive share (measured before wiring)
Population: every `fix` PR of greenbelay and greengate outside t86's window
that the check refuses (body and landed plans read), so t86 read none. The
whole population, not a draw: 17 greenbelay, 35 greengate.

Criterion: a refusal is true when the PR as a whole corrects what a harness
part does (a hook, guard, gate, skill or always-on text), wherever the
corrected line sits. It is false when the PR corrects something else and
touches a harness path incidentally.

- False: greenbelay #271 (an installer and doctor fix). 1 of 17.
- greengate: 0 of 35. Together 1 of 52, 2%: under the one-fifth bar.
- Strict reading (the edit *in the harness path* is only comments, tests or
  incidental): greenbelay #271, #283, #93, #50, #12 (5 of 17, 29%), greengate
  #171, #335 (2 of 35), together 7 of 52, 13%. It does not decide: ADR-0079
  asks about the change, and those PRs correct a guard or gate from a helper
  file. It does show the path list misses helper files.
- 16 refusals of old greengate PRs have non-conventional titles and are not
  `fix` PRs. All false would give 17 of 68, 25%; the commit gate now requires
  conventional titles.

The per-PR labels go in `docs/change-cause.md`.

## Behaviour
- Release first: the next minor of greenbelay from `main`, which already holds
  `change-cause` (v6.36.0 predates it). Both workflows download that release's
  linux tarball through `gh release download` and check its pinned SHA256, as
  `ci.yaml` does greenspotter. Neither builds, and a PR's source changes do not alter the binary that
  judges it. A PR that edits the workflow does; only review catches that.
- `.github/workflows/change-cause.yaml`, job `change-cause`, on
  `pull_request` `[opened, synchronize, reopened, edited]`. Full-depth
  checkout, `permissions: contents: read`, timeout, a concurrency group per PR
  with `cancel-in-progress`, `shell: bash`. It runs
  `change-cause --title … --base origin/<base> --body-file <file>`, title, body
  and base reaching the shell through `env:` only, capturing `2>&1` and the
  code with `|| rc=$?`. The output goes to the job summary in a fenced `text`
  block; on failure an `::error` annotation titled by the code (1 refused, 2
  usage, 3 git or I/O), and on 1 it says: in CI, instead of the "Then rerun"
  command, edit the PR description; the check restarts by itself; do not use
  "Re-run jobs" (it replays the old description). It exits with `rc`.
- `.github/workflows/change-cause-recount.yaml`: `schedule` on the 1st and
  `workflow_dispatch` (optional `month`, `YYYY-MM`, default the previous one,
  through `env:`). Full-depth checkout, `permissions: contents: read,
  pull-requests: read`, `GH_TOKEN`, timeout, the same pinned download.
- `scripts/change_cause_recount.py` lists `gh pr list --base main` merged in
  the month and adds one detached temporary worktree (removed on every exit
  path, SIGTERM included). For each PR it fetches `refs/pull/<n>/head`, checks
  it out and runs the binary with `--base <mergeCommit>^1 --title --body-file
  --json`: the three-dot diff is the whole PR for a merge, squash or rebase
  merge, and plans are read as the gate saw them. It prints, to stdout and the
  job summary, the month, the checker's version, the PRs listed, the five
  verdict counts, the named share `named / (named + refused)` (`n/a` when both
  are 0) and each refused PR as a link with its title.
- It fails, printing the reason to stderr and no counts, on a `gh` or git
  error (an unfetchable pull ref included), a binary exit other than 0 or 1,
  output that is not JSON, a list that reaches the limit (exit 1), or a
  malformed `month` (exit 2).
- The counts are retrospective: the current checker over current PR metadata.
  A refused PR is a candidate escape, not proof that it merged red, and the
  summary says so.

## Stock option
No GitHub Action or `gh` verb judges a PR by this repository's rule, so the
binary judges and the script only lists, checks out and counts; `gh pr list
--json` cannot read each PR's plans, and its file list stops at 100.

## Phases
- [x] Phase 0 — release the next minor, as its own PR, merged, tagged and published before Phase 1 pins its checksum: `Cargo.toml` (version and inter-crate pins), `Cargo.lock`, `greenharness.toml`, `CHANGELOG.md` (`## v<version>` section)
- [x] Phase 1 — the PR check: `.github/workflows/change-cause.yaml`
- [x] Phase 2 — the recount: `scripts/change_cause_recount.py`,
  `scripts/test_change_cause_recount.py`,
  `.github/workflows/change-cause-recount.yaml`, `.github/workflows/ci.yaml`
  (runs the script test beside the other script tests), `Makefile` (`lint`)
- [x] Phase 3 — record: `docs/change-cause.md` (the sample with its PR
  numbers and labels, where the check runs, how to recount), `CHANGELOG.md`

## Verification
- Phase 0: the published linux asset runs `change-cause --help`.
- Phase 1: the released binary on a scratch branch holding a harness `fix`:
  empty body → 1; `Cause:`+`Target:` → 0; `Exempt:` → 0. On this PR,
  `change-cause` is green. On a scratch PR from and into this branch with a
  harness `fix`: red with the next step readable; editing only the body turns
  it green and `gh pr checks` reads the newer run; then close it.
- Phase 2: `python3 -I scripts/test_change_cause_recount.py`, on a temporary
  git repository with `gh` and the binary stubbed (no build): exit 1 counted;
  exit 2, 101, a signal, a `gh` or git error, non-JSON, a malformed month and a
  full list fail with no counts; no judged fix gives `n/a`; default month in
  January; a two-commit rebase whose harness change comes first passes both
  commits' paths; `git worktree list` is unchanged after success, failure and
  SIGTERM. The binary's own diff and plan handling is covered by
  `tests/change_cause.rs`. Then the script for 2026-11 against the released
  binary: the total equals an independent `gh pr list` count and #271 is listed
  refused. After the merge, dispatch the workflow once and read its summary.

Observed before the push (2026-12-22):
- Phase 0: v6.37.0 published (PR #604; the release run needed 4 attempts, the
  macOS jobs not acquired). Linux asset SHA256 `e9c2523a…2109` equals
  `SHA256SUMS`; the macOS asset runs `change-cause --help`.
  The Linux asset was not run here (no Docker daemon): the PR's own
  `change-cause` check is its first run.
- Phase 1: the committed step, run locally under `bash -eo pipefail` with the
  released binary: empty body → 1 with the next step, `Cause:`+`Target:` → 0,
  `Exempt:` → 0, a missing base → 3. The PR's own check and the scratch PR are
  to be recorded in the pull request.
- Phase 2: the script test, 9 tests OK after the review fixes. 2026-11 with the released binary: 191
  PRs, equal to `gh pr list`; 6 refused (#271 among them), unchanged on the final code, 39 exempt by type,
  146 not-harness, 0 named; no worktree left.

## Implementation review
- implementation-review (opus): approve-with-changes twice, confirming delta approve; timeouts, backoff, cleanup, deadline argument, names fixed; 214k, 209 s.
- backend, lang:python: round 1 approve-with-changes, fixed (exit tests, checked `gh` items, enum, PR numbers), then approve; 214k, 248 s.
- platform, unix: round 1 approve-with-changes, fixed (header comment, no prompt, `--limit`, locked worktree, `nan`), then approve; 212k, 281 s.

## Rollback
Revert the workflow PR: no data is written and no branch protection changes. The Phase 0 release is not reverted (crates.io is immutable); a bad one is superseded by the next version.

## Decision log
- 2026-12-22 — the branch carries a `chore(adr)` pack refresh (ADR-0120,
  ADR-0121), which `worktree-task` puts before the plan commit.
- 2026-12-22 — no retry inside the recount: a failed month is rerun with
  `-f month=YYYY-MM`. Each call has a timeout.
- 2026-12-22 — the check is a CI job that downloads a released binary.
  `ci.project-mode` (ADR-0111) forbids a build or test step on an `rnd`
  repository's pull request, so it builds nothing, like `adr.yaml`. A push gate
  would see no PR title or body and need a trust grant.
  `decided-by: agent (ADR-0080)`. Left over: this repository's migration to the
  single verify-only job, where this check must still block; wiring in
  greengate. The recount test joins the script tests already in the `rust` job
  and moves with them.

<!-- panel: repos=greenbelay reviewers=backend,lang:python,platform,tui,unix body-sha=d519dd3b9834 -->
