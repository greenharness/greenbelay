+++
type = "task"
mode = "afk"
status = "open"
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
