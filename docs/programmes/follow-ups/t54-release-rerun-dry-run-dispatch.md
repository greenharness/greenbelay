+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Dry-run `workflow_dispatch` for Release rerun

## Question

`release-rerun.yaml` runs only on `workflow_run` of Release, and a workflow
run uses the default branch's copy, so its first real exercise is the next
stalled release. t47 carried a `workflow_dispatch` dry run that would replay
the classifier on a named Release run without rerunning it. Should the
workflow gain that trigger, so a change to the rerun logic can be checked
before it meets a real stall?

## Look at

- `.github/workflows/release-rerun.yaml`: the trigger and the classify step.
- `scripts/release_rerun.py`: the exit codes (0 rerun, 1 skip, 3 crash).
- t47 Resolution: "Carried, not built".

## Answer looks like

- A PR that adds a `workflow_dispatch` input for a run id, which reports the
  classifier decision and reruns nothing, or a written reason it is not needed.

## Resolution

gist: `release-rerun.yaml` gains a `workflow_dispatch` dry run: given a Release run id it classifies attempt 1 with the same script, prints what a real run would do, and reruns nothing.

- Input `run_id` (digits, else exit 2); a dispatch checks out the dispatched ref, so a branch's `scripts/release_rerun.py` is the one exercised (`gh workflow run release-rerun.yaml --ref <branch> -f run_id=<id>`). The `workflow_run` path is unchanged.
- The step prints `dry run: would rerun the failed jobs; nothing rerun` (exit 0) or `dry run: would not rerun; nothing rerun` (exit 1), fails on exit 2 or 3, and never calls `gh run rerun`.
- Checked locally with a stub `gh`: dry run never reruns, `abc` exits 2, `bash -n` and a YAML load pass. The first real dispatch is possible only after merge (GitHub lists a dispatch trigger once the file is on the default branch): `gh workflow run release-rerun.yaml -f run_id=<a Release run>`.
- Plan: docs/plans/2026-12-15-release-rerun-dry-run-dispatch.md.
