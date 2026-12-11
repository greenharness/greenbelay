+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# the pre-commit cargo-test declaration and CI's test step differ by `--locked`

## Question

greengate's tree-parity (greengate#695) compares a CI step skipped on a
built-in test gate with the blocking `pre-commit` declaration the gate defers
to. On greenbelay it warns that `.github/workflows/ci.yaml` (the skipped test
step, around line 264) runs `cargo test --workspace --all-features`, while
`greengate.conf` (the `pre-commit cargo-test` line, around line 20) runs
`cargo test --workspace --all-features --locked`. Which of the two should
change so that both commands are the same, both with `--locked` or both
without?

## Look at

- `.github/workflows/ci.yaml`: the comment above the step says job `msrv`
  holds the lockfile, which is why the step has no `--locked`.
- `greengate.conf`: the `cargo-test` declaration and its comment.
- `greengate tree-parity` output once greengate ships #695.

## Answer looks like

A merged PR in which the two commands are token for token the same, and
`greengate tree-parity` prints no warning for the skipped test step.
