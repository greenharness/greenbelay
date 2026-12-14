+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Rerun a release whose macOS job was never given a runner

## Question

[t46](t46-macos-runner-waits.md) counted 3 of 67 release attempts in 30 days that stalled because GitHub never gave a macOS job a runner (cancelled at about 15 min, no steps, no `runner_name`); each had to be rerun by hand before anything was published (v6.21.0, v6.28.1, v6.29.0). 15 of 18 reruns got a runner. Should the Release workflow rerun its failed jobs once by itself when the failure is a job that was not acquired, for example from a `workflow_run` job that calls `gh run rerun --failed`? What tells an unacquired job from a real failure, and how is the rerun kept to one?

## Look at

- `.github/workflows` release workflow and its macOS jobs
- t46 Resolution: the signature of an unacquired job and the recount recipe

## Answer looks like

A merged pull request in which a Release run that failed only on unacquired macOS jobs is rerun once, and a failed build or test is never rerun; or a Resolution saying why not.
