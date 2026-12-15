+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Concurrency key on the Release rerun

## Question

`release-rerun.yaml` reruns a Release run's failed jobs once. Nothing stops
two triggers for the same triggering run from both calling `gh run rerun`.
t47 carried a `concurrency` key on the triggering run id to make that
impossible. Is it needed, given the attempt-1 guard, and if so does the key
group by run id?

## Look at

- `.github/workflows/release-rerun.yaml`: the attempt-1 guard and the rerun step.
- t47 Resolution: "Carried, not built".

## Answer looks like

- A PR that adds a `concurrency` group keyed on the triggering run id with
  `cancel-in-progress: false`, or a written reason the attempt guard suffices.

## Resolution

gist: the attempt-1 guard does not suffice; a `concurrency` group on the Release run id plus a live attempt check just before `gh run rerun` make the rerun happen once, bounded by a 2-minute wait for attempt 2.

- The event's `run_attempt` is frozen when the event is made: a duplicate delivery, or a person re-running the `Release rerun` run, still reads attempt 1 and would rerun again (attempt 3).
- A `concurrency` key alone serialises, it does not dedupe: a queued second trigger still runs. So the step reads the Release run's attempt live just before the rerun and stops on anything but 1 (`already rerun (attempt N)`); a failed read fails the step and reruns nothing.
- `group: release-rerun-${{ github.event.workflow_run.id || github.run_id }}`, `cancel-in-progress: false`: the id is stable across attempts; an event with no `workflow_run` (t54's dispatch) gets its own group. The check sits after the classifier, so t54's dry run never reaches it.
- After the rerun the step polls every 5 s, at most 2 minutes, until attempt 2 is visible, else fails with `::error::`. Bounded, not durable: a rerun GitHub accepts but does not show within the wait can still be rerun once more by a queued trigger; a durable marker is not worth it at 3 stalls in 30 days.
- Not exercised live before merge (`workflow_run` runs from main): seven stub-`gh` cases of the step's shell were (plan, Observed results). The harness is not committed, so a later edit to the step is unguarded by a test; worth it only if the step grows. First real check: the next stall, `gh run list --workflow=release-rerun.yaml`.
- Plan: docs/plans/2026-12-15-release-rerun-runs-once.md.
