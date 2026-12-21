---
status: active
branch: prog/follow-ups/t89-home-print-git-config-macos-flake
repos: [greenbelay]
ticket: greenbelay:follow-ups/t89-home-print-git-config-macos-flake
---
# Steady the home_print git config flake

## Goal

`anything_else_in_a_git_config_is_unexplained` fails on macOS CI with `Removed` for `Modified`, without weakening what it checks.

## Cause

`Scratch::new` names its directory from pid and a nanosecond clock. On a coarse clock two parallel tests with the same label (`writer`) share a directory; one's Drop removes the other's file.

## Steps

1. Name the scratch directory from a process-wide atomic counter instead of the clock.

## Verification

`cargo test -p greenbelay-guard home_print` passes, a loop of 200 runs of the test has no failure, and `cargo test --workspace` passes.

## Code review

Declared code review for greenbelay: none — a test helper only.
