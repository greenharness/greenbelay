+++
type = "task"
mode = "afk"
status = "open"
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
