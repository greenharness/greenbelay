+++
type = "task"
mode = "afk"
status = "open"
due = "2027-01-15"
blocked_by = []
repos = ["greenbelay"]
+++
# Check Release rerun on its first real stalled release

## Question

t47's `Release rerun` workflow merged (#506) with its classifier tested and
backtested on three past stalls, but the workflow itself was never run:
`workflow_run` uses the default branch's copy, so the first real exercise is
the next Release run that stalls on an unacquired macOS job. Does that run
get rerun once, with the rerun's own run as attempt 2 and no rerun after it?

## Look at

- `gh run list --workflow=release-rerun.yaml`: the first run after #506.
- The Release run it triggered: its attempt 2 and the `release_rerun.py`
  decision in the job log.
- t47 Resolution: "Not checked before merge".

## Answer looks like

- The first real rerun observed as intended, with the run ids and the
  decision recorded in this ticket's Resolution; or a fault, filed as its own
  ticket.
- From t55's Resolution: a duplicate trigger or a hand re-run of the
  `Release rerun` run prints `already rerun (attempt 2)` and no attempt 3.
