---
status: done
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

`cargo test -p greenbelay-guard home_print` passes, a loop of 200 runs of the test has no failure, and `cargo test --workspace` passes (see Observed for the slot-run exceptions).

## Observed

- `cargo test -p greenbelay-guard --lib home_print` (macOS, local): 31 passed, 0 failed.
- The built test binary run 200 times with the `home_print` filter: 0 of 200 failed. The race did not reproduce here before the fix, so the loop shows no regression, not the cure; the cause is by reading `Scratch::new`.
- `cargo test --workspace` in a detached slot run: all `greenbelay-guard` tests pass; 4 `tests/worktree.rs` signal tests failed there (cause not investigated) and `cargo test --test worktree` in the foreground passed 35 of 35.
- No assertion in the test or in `named` changed.

## Implementation review

- implementation-review: approve-with-changes. Verification record was bare; fixed above. Hand checks: `beacon.rs` and `session_state.rs` nanos are not scratch paths (not shared), so no change.

## Code review

Declared code review for greenbelay: none — a test helper only.
