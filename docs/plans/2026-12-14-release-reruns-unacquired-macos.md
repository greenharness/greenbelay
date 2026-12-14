---
status: done
branch: prog/follow-ups/t47-release-reruns-unacquired-macos
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t47-release-reruns-unacquired-macos
plan-id: p-01M9SPJM7XY6VP4S37SGNS1WWZ
---
# Rerun a release whose macOS job was never acquired

## Review panel

👉 **Decide:** none — approve if one rerun of an all-unacquired Release run is the whole fix.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, lang:python, platform, unix, tui (sonnet-5-5).
**Changed by review:** crash exits 3, never a skip; paginated jobs fetch stated; residual cancel case and boundary tests added.
**Verdicts:** round 1 five approve-with-changes; round 2 one approve, four approve-with-changes (low/medium only); carried: dry-run dispatch, concurrency key, richer log line.

## Picture

```
Release (tag push)
  job cancelled at ~15 min, no runner, no steps  --\
  any job failed for a real reason ----------------+--> run ends not-success
                                                      |
  Release rerun (workflow_run, attempt 1 only) <-----/
    release_rerun.py: every failed job unacquired?
      yes -> gh run rerun --failed   (attempt 2: ignored)
      no  -> nothing
```

The picture shows the one decision this change adds: rerun once only when every failed job never got a runner.

## Goal

GitHub sometimes never gives a macOS job a runner (t46: 3 of 67 release attempts in 30 days; a rerun got a runner 15 times in 18). Today each stalled release is rerun by hand. A new workflow reruns the failed jobs once when, and only when, every failed job of the Release run is one that was not acquired.

## Non-goals

- No change to `release.yaml`, to CI's macOS test job, or to any timeout.
- No second runner label or pool change (t46: not measured).

## Code review

- greenbelay: none — one workflow and a small Python classifier with tests; no Rust change.

## Behaviour

- `.github/workflows/release-rerun.yaml` runs on `workflow_run` of Release, completed, not success or skipped, and `run_attempt == 1`; attempt 2 is ignored, so the rerun happens once.
- `scripts/release_rerun.py` reads the attempt-1 jobs. Unacquired means conclusion `cancelled`, no `runner_name`, no step with a conclusion, and at least 14 minutes from `created_at` to `completed_at` (t46's signature). Any other failed, cancelled or timed-out job is a real failure: no rerun.
- Exit codes: 0 rerun (at least one failed job, every one unacquired; skipped jobs ignored), 1 no rerun (a real failure, no failed job, or an empty list), 2 usage, 3 unreadable input or any crash. The workflow reruns on 0, stays quiet on 1 and fails on anything else, so a crash never looks like a skip.
- The workflow fetches `gh api --paginate --jq '.jobs[]' repos/<repo>/actions/runs/<id>/attempts/1/jobs | jq -s .` (one JSON array of every page's jobs, as `--paginate` alone prints concatenated documents), under `permissions: actions: write`, appends the script's `rerun:`/`skip:` line to the job summary, and on 0 runs `gh run rerun <id> --failed`.
- Known residual: a person cancelling a run after its macOS job queued 14 minutes or more looks unacquired and is rerun once; harmless: for `build` nothing has published yet, and for `verify-brew` (after `publish-tap`) the rerun repeats only the post-publish check. `standalone` has a 10 minute timeout, under the 14 minute signature, so it is never auto-rerun.

## Phases

- [x] Phase 1 — classifier, workflow, tests wired into lint and CI: `.github/workflows/release-rerun.yaml`, `scripts/release_rerun.py`, `scripts/test_release_rerun.py`, `Makefile`, `.github/workflows/ci.yaml`

## Verification

- `python3 -I scripts/test_release_rerun.py`: unacquired-only reruns; a real failure, a `timed_out` job, or no failed job does not; a hand-cancelled, runner-bearing or stepped job is not unacquired; the 14:00 / 13:59 boundary; missing `completed_at`; `steps: null`; unreadable input exits 3.
- The workflow YAML is parsed with Ruby or a YAML loader before the push.
- `workflow_run` uses the default branch's copy, so the workflow cannot run before merge. After merge, on the first real stall: `gh run list --workflow=release-rerun.yaml` shows a run, the Release run shows attempt 2, and the summary holds the `rerun:` line.
- Revert: delete `release-rerun.yaml`; no data is written.

## Full reviews (reference)

Five seats, two rounds; findings and dispositions are in the ledger (`greenbelay plan-review stats`).

## Observed results

| Check | Input | Expected | Actual |
|---|---|---|---|
| unit suite | `python3 -I scripts/test_release_rerun.py` | 14 pass | 14 OK |
| YAML | `ruby -ryaml` load of `release-rerun.yaml` | loads | yaml ok |
| backtest, stalled | attempt-1 jobs of runs 48424102322, 48351464135, 46700776048 (and its attempt 2) | `rerun:` exit 0 | `rerun: 1`, `1`, `2` (attempt 2: `1`) job(s) not acquired, exit 0 |
| backtest, real failure | runs 43617034578 (brew verify), 43614594979 (tap publish) | `skip:` exit 1 | `skip: real failure in …`, exit 1 |

Not checked before merge: the workflow itself (`workflow_run` runs from the default branch); first real stall: `gh run list --workflow=release-rerun.yaml`.

## Implementation review

- implementation-review round 1: approve-with-changes; fixed: backtest recorded above, plan closed, docstring, two names (`_parse_timestamp`, `document`); other candidates fine.
- delta: approve; all four round-1 findings resolved, no new finding.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:python,platform,unix,tui body-sha=9f78df6cccad -->
