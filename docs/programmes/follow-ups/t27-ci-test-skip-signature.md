+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: the CI test step and both commands that earn its signature now enable
every feature; 5 injected tests had never run in CI.

No, the gate did not cover what the step covers, and the other way round.
`pre-push-cargo-test` is earned two ways: the built-in push gate runs `cargo
test --workspace --all-features`, and a push defers to the stamps of the
`pre-commit cargo-test` declaration, which ran the CI step's own `cargo test
--workspace --locked`. `--all-features` turns on `test-hooks`, which adds the
5 `injected::` tests of `tests/quiet.rs` (2679 tests against 2674, none
lost). So CI never ran them, and a signature from the declaration had not
either.

Both commands changed: the step runs `cargo test --workspace
--all-features`, the declaration adds `--all-features` and keeps `--locked`.
The step drops `--locked`; job `msrv` still checks the lockfile on every run.
`greengate tree-parity` now prints nothing. It compares a step with the
built-in gate only, never with the declaration the gate defers to, which is
how that half stayed unseen.

Plan: `docs/plans/2026-12-08-ci-test-step-matches-gate.md`.
