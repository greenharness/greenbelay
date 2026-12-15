---
status: done
branch: prog/follow-ups/t55-release-rerun-concurrency
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t55-release-rerun-concurrency
plan-id: p-01M9W84BDJY9K1AN6W3P7NB7C9
---
# Release rerun runs once per Release run

## Review panel

👉 **Decide:** none — approve if a group key plus a live attempt check is the whole once-only guarantee.
📍 greenbelay · 1 phase · 1 release · next: Phase 1. Panel: backend, platform (sonnet-5-5), codex.
**Changed by review:** live check moved after the classifier; poll until attempt 2, bounded guarantee stated; fails closed.
**Verdicts:** r1 two approve-with-changes; codex approve-with-changes (1 high); final two approve-with-changes; 4 carried; words 483 → 696 (×1.44, corrections); remove 0.
📄 Full reviews: [2026-12-15-release-rerun-runs-once.reviews.md](2026-12-15-release-rerun-runs-once.reviews.md)

## Picture

```
Release run R ends (attempt 1, not success)
  trigger A --\
  trigger B --+--> group release-rerun-<R>, one at a time
                     live: R.run_attempt == 1 ?
                       yes -> classify -> gh run rerun R --failed
                       no  -> "already rerun (attempt N)", exit 0
```

Two triggers for one Release run take turns, and the second finds attempt 2 and stops.

## Goal

`release-rerun.yaml` must rerun a Release run's failed jobs at most once. Today only the event payload's `run_attempt == 1` guards it, and that value is frozen when the event is made. A duplicate delivery, or a person re-running the `Release rerun` run itself, carries the same payload and calls `gh run rerun` again (attempt 3).

## Non-goals

- No change to `scripts/release_rerun.py` or to which jobs count as unacquired.
- No `workflow_dispatch` dry run: that is t54, a sibling ticket editing the same file. Whichever merges second rebases; the group key below works for both.

## Code review

- greenbelay: backend, platform

## Behaviour

- A `concurrency` block on the workflow: `group: release-rerun-${{ github.event.workflow_run.id || github.run_id }}`, `cancel-in-progress: false`. A Release run keeps its id across attempts, so every trigger for one Release run shares a group. The `github.run_id` fallback gives an event with no `workflow_run` (t54's dispatch) a group of its own, so it never queues behind, or displaces, a real rerun.
- The key alone serialises; it does not dedupe: a queued second trigger would still run and rerun. So, when the classifier says rerun and just before `gh run rerun`, the step reads the Release run live (a dry run, t54, never reaches it): `gh api repos/$REPO/actions/runs/$RUN_ID --jq .run_attempt`. A failed live read fails the step (`bash -eo pipefail`) and reruns nothing. Anything but `1` prints `run <id>: already rerun (attempt N)` to the job summary and exits 0. Under the group, two triggers cannot both read attempt 1 provided the first's `gh run rerun` has made attempt 2 visible before the second starts. That is an assumption, so after `gh run rerun` the step polls the live `run_attempt` until it is 2 (at most 2 minutes, inside the 5-minute timeout) before it ends; on timeout it fails with `::error::`. The guarantee is therefore bounded, not durable: a rerun GitHub accepts but does not show within the poll, or a POST whose answer is lost, can still let a queued duplicate rerun once more. A durable marker is not worth its cost for 3 stalls in 30 days.
- Attempt 2's own completion event shares the group (the run id is stable across attempts). It queues behind or replaces a pending duplicate, and the job `if` or the live check ends it, so it cannot block a needed rerun.
- A pending run is replaced by a newer pending run in the same group whatever `cancel-in-progress` says; both are duplicates of one Release run, so dropping one loses nothing.
- Answer to t55: the attempt-1 guard does not suffice (a re-run of `Release rerun` reruns again); the key is needed, groups by the triggering run id, and needs the live check beside it.

## Phases

- [x] Phase 1 — concurrency key and live attempt check, and update the header comment's "Once means attempt 1 only" to describe the group and the live check: `.github/workflows/release-rerun.yaml`; ticket Resolution.

## Verification

- `actionlint .github/workflows/release-rerun.yaml` passes.
- Piloted run of the step's shell (the `run:` block extracted with `yq '.jobs.rerun.steps[1].run'`) with a stub `gh` on PATH: `run_attempt` 1 with a jobs list of one unacquired job → the stub logs `run rerun`; `run_attempt` 2 → `already rerun (attempt 2)`, exit 0, no `run rerun` call.
- Not checked before merge: the workflow itself (`workflow_run` runs from the default branch). After merge, on the next stall: `gh run list --workflow=release-rerun.yaml`; re-running that run by hand prints `already rerun (attempt 2)`. No earlier live check exists: `gh run list --workflow=release-rerun.yaml` lists no run yet (2026-12-15), and a run for a successful Release would be skipped by the job `if` and prove nothing about the group.
- Revert: remove the `concurrency` block and the attempt check.

## Observed results

| Check | Input | Expected | Actual |
|---|---|---|---|
| lint | `actionlint .github/workflows/release-rerun.yaml` | passes | exit 0 |
| fresh | unacquired job; live attempt reads 1, then 2 | one rerun, exit 0 | 1 rerun, 2 live reads, exit 0 |
| late visible | reads 1, then 1, 1, 2 | one rerun, polls, exit 0 | 1 rerun, 4 reads, 2 sleeps, exit 0 |
| already rerun | reads 2 | `already rerun (attempt 2)`, no rerun, exit 0 | as expected, exit 0 |
| never visible | reads stay 1 (sleep stubbed) | `::error::`, non-zero | 1 rerun, 25 reads, 24 sleeps, `::error::`, exit 1 |
| read fails | live read exits 1 | non-zero, no rerun | exit 1, 0 reruns |
| poll read fails | reads 1, then fail, fail, 2 | one rerun, keeps polling, exit 0 | 1 rerun, 4 reads, 2 sleeps, exit 0 |
| real failure | a failed `test` job | skip, no live read | `skip: real failure in test`, 0 reads, exit 0 |
| t54 dry run | `DRY_RUN=true`, live attempt 2 | classifies, no live read, no rerun | `dry run: would rerun the failed jobs; nothing rerun`, 0 reads, exit 0 |

Each case ran the step's `run:` block (extracted with `yq '.jobs.rerun.steps[1].run'`) under `bash --noprofile --norc -eo pipefail`, with a stub `gh` and a stub `sleep` on PATH; the harness is not committed (see the Resolution). Not checked before merge: the workflow itself (`workflow_run` runs from the default branch); first real check is the next stall.

## Decision log

- 2026-12-15: carried from the panel: the stub cases above cover the poll and the failed read; the poll reads every 5 s. The Picture draws the live check before classify; the workflow classifies first (Behaviour's order); the Picture is left as reviewed.
- 2026-12-15: t54 (dry-run dispatch) merged first (#522); this branch was rebased onto it by hand and every case above was run again on the merged step. The check sits in the rerun branch only, so t54's dry-run branch never reaches it.

## Implementation review

- implementation-review r1 approve-with-changes (57k, 121 s); fixed: holds-until ceiling, header sentence; deliberate: due follow-up filed to the inbox (ticket agents file no tickets). Delta: approve (19k, 21 s).
- backend r1 approve-with-changes (48k, 24 s); fixed: poll read failure ends at the bound's error, `::notice::`; deliberate: stub harness not committed (stated in the Resolution). Delta: approve (14k, 9 s).
- platform r1 approve (39k, 16 s); its optional poll-read note is fixed with backend's.
- after the hand-resolved rebase onto t54 (#522): implementation-review, backend and platform deltas approve (19k/17k/17k, under 20 s each); no new finding.

<!-- panel: repos=greenbelay adds= reviewers=backend,platform body-sha=f4a536a47eb6 -->
