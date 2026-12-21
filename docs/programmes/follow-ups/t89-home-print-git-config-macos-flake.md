+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Steady the macOS flake in `home_print::tests::anything_else_in_a_git_config_is_unexplained`

## Question

`home_print::tests::anything_else_in_a_git_config_is_unexplained` failed on macOS CI for PR #590 (run 50806838453): a filesystem event came back as `Removed` where `Modified` was expected, at `home_print.rs:1515`. A rerun of the failed jobs passed. It is unrelated to the lock and beacon tests of t84. Make the test pass reliably without weakening what it checks, so that it no longer depends on which filesystem event the macOS runner reports first.

## Look at

- `crates/greenbelay-guard/src/home_print.rs`: the test and the line it asserts at (around 1515), and how the event kind is read.
- `docs/programmes/follow-ups/t46-macos-runner-waits.md`: the earlier macOS runner wait changes.

## Answer looks like

The test still checks that anything else in a git config is unexplained. It no longer depends on the order or kind of filesystem event macOS reports. The test run 200 times in a loop has no failure. `cargo test --workspace` passes.

## Resolution

gist: the flake was two parallel tests sharing one scratch dir; `Scratch::new` now names it from a counter, not the clock

`Scratch::new` named its directory from the pid and a nanosecond clock; a coarse clock gave two parallel tests the same name and one test's Drop removed the other's file. A process-wide counter replaces the clock; no assertion changed. Plan: docs/plans/2026-12-21-steady-home-print-git-config-flake.md.
