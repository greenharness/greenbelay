+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# macOS jobs wait 15 minutes for a runner

## Question

Twice in the drift-block release, a macOS job sat for the full 15 minutes without a runner and was cancelled with no steps run: release PR #436's macOS test job, and the aarch64-apple-darwin build of the v6.29.0 release workflow, which was cancelled before anything was published. Both cleared on a rerun. Does the macOS job need a fallback, a longer allowance, or a count of these waits first? Is it worth a plan before the next one?

## Look at

- greenbelay's release workflow and its macOS job timeouts (`.github/workflows`)
- the cancelled runs of PR #436 and of the v6.29.0 release

## Answer looks like

A Resolution with how many macOS jobs in the last 30 days waited past five minutes for a runner, and whether a rerun or a second runner label would cut the wait. A plan is filed only if the count says it is worth one.

## Resolution

gist: 61 of 692 macOS jobs in 30 days waited over 5 min and 25 never got a runner (GitHub's hosted arm64 capacity, not our timeouts or our concurrency); a rerun cleared 15 of 18, and three releases stalled, so one follow-up is worth filing: re-run a release's macOS job that was not acquired.

- Window: every CI and Release run created 2026-11-14 to 2026-12-14 (575 runs), every attempt (`jobs?filter=all`), jobs whose labels name macOS: 721 not skipped (CI `tests (macos-latest)` 530, Release `aarch64-apple-darwin` 67, `x86_64-apple-darwin` 67, `brew can install what was published` 57). All on `macos-latest`, all GitHub-hosted.
- Waits (`started_at - created_at`) of the 692 that got a runner: 616 under a minute, 39 about 5 min, 22 about 10 min; 61 over 5 min, 22 over 10 min. The waits are quantised at 300 s and 605 s.
- 25 jobs never got a runner and ended `cancelled` at 15:01 with no step: 17 CI test jobs and 8 Release jobs. (Four more, with no runner, were cancelled after 2 to 12 min; the one checked was superseded by `cancel-in-progress` on a newer push, and they are not counted.) The annotation on each reads "The job was not acquired by Runner of type hosted even after multiple attempts" and "Due to capacity constraints, jobs targeting macOS arm64 runners may experience longer queue times." So GitHub tries to place the job every 5 min and gives up after the third try.
- The two named incidents: PR #436's run 48357786338 (attempt 1 cancelled, attempt 2 green) and the v6.29.0 release 48424102322 (attempt 1 `aarch64-apple-darwin` cancelled, attempt 2 green). Two other releases also stalled: v6.21.0 (46700776048, three attempts) and v6.28.1 (48351464135, three attempts).
- Not our load: during 15 of the 25 waits this repository had no macOS job running at all, and at most 3 in the others. On the two worst days (12-08, 12-09), 240 ubuntu and 40 windows jobs from 40 CI runs waited under 5 min each, and none went without a runner.
- A longer allowance does nothing: `timeout-minutes` (20 for CI tests, 30 for the release build) starts when the job runs, and the 15-minute limit is GitHub's own. A second label does not act as a fallback either: `runs-on` labels must all match, so a second label narrows the pool. Pinning `macos-15-intel` for the x86_64 build would move it to another pool, but no job here has used that pool, so its queue is not measured.
- A rerun works: of the 18 cancellations with a later attempt, 15 got a runner on the next attempt and 3 did not (two of the releases needed a third attempt). 7 had no rerun; a later push replaced them.
- Verdict: a CI test job that waits only delays a PR, and a rerun or the next push clears it, so CI needs nothing. A stalled release is worse: the release has to be rerun by hand before anything is published, and that happened 3 times in 67 release attempts. Follow-up to file (the driver files it): when the Release workflow fails because a macOS job was not acquired (cancelled, no steps, no runner), re-run the failed jobs once automatically, for example from a `workflow_run` job that calls `gh run rerun --failed`. Nothing is changed here.
- Recipe to recount: list the runs with `gh api 'repos/greenharness/greenbelay/actions/runs?created=<from>..<to>'` in windows under 1000 runs, then for each CI and Release run read `actions/runs/<id>/jobs?filter=all` and keep the jobs whose `labels` match `macos`. The wait is `started_at - created_at` for jobs with a `runner_name`. A job that was not acquired has no `runner_name`, no steps, conclusion `cancelled`, and `completed_at - created_at` of about 15 min.
