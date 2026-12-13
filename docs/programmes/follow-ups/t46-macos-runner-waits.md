+++
type = "task"
mode = "afk"
status = "open"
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
