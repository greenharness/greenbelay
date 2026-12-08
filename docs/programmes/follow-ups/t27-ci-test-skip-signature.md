+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# CI skips cargo test on a signature of a different command

## Question

Seen by t25's session on 2026-12-08: the commit gate warns that the
`cargo test` step of `.github/workflows/ci.yaml` (line 261) is skipped on a
signature of `pre-push-cargo-test`, which runs a different command than the
step's `cargo test --workspace --locked`. Does the gate cover what the step
covers, and which of the two commands changes?

## Look at

- `.github/workflows/ci.yaml`, the `greensummit` attest step and the test step
- the repository's pre-push gate configuration for `pre-push-cargo-test`
- the warning's own text at commit time

## Answer looks like

A PR after which the warning is gone and the skipped step and the gate run
the same tests, or the measured reason the difference is harmless.
