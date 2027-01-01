+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Check the Release rerun dry-run dispatch on real runs

## Question

t54's `release-rerun.yaml` gained a `workflow_dispatch` dry run (#522), and
its plan left the dispatches that need the file on the default branch
pending: on a stalled Release run, on a real-failure or successful one, and
with `run_id=abc`. Do the dry run's three outcomes hold on the live workflow:
would-rerun for a stalled run, would-not-rerun for a real failure, and exit 2
with the usage for a bad id?

## Look at

- `.github/workflows/release-rerun.yaml`: the dispatch input and the classify
  step.
- `docs/plans/2026-12-15-release-rerun-dry-run-dispatch.md`: the "Pending
  until after merge" line.
- t54 Resolution: "I haven't dispatched it on a stalled run, a real-failure
  run and a bad id."

## Answer looks like

- Three dispatches, `gh workflow run release-rerun.yaml -f run_id=<id>`, with
  the step summary and exit code of each recorded in this ticket's
  Resolution: a stalled run reads `dry run: would rerun the failed jobs;
  nothing rerun`, a real failure reads `dry run: would not rerun; nothing
  rerun`, and `abc` exits 2; or a fault, filed as its own ticket.
