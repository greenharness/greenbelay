+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Share the GIT_* scrub list and test map_git's early return

## Question

Two low findings from t22 (PR #407, greenbelay 6.26.1), none blocking:

1. The seven-name `GIT_*` scrub list appears twice in `programme.rs`: in
   `map_git` and in the temp-repo test helper. Make it one constant both use.
2. The `map_git` past-deadline test passes even without the early return
   before the spawn; only the `wait_by` tests catch a missing bounded wait.
   Add a test with a stub `git` (on `PATH`, sleeping) that fails when the
   early return is removed.

## Look at

- `crates/greenbelay-process/src/programme.rs` (`map_git`, `wait_by`, tests)
- `docs/plans/2026-12-08-programme-module-tidy.md`
- `t22-programme-module-tidy.md`, Resolution

## Answer looks like

A PR with the shared constant and the stub-`git` test (shown to fail
without the early return), in a greenbelay patch release.
