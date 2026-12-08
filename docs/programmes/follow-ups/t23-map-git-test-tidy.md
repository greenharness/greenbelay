+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: the `GIT_*` scrub list is one constant (`GIT_REPO_VARS`), and a test fails when the map read spawns past its deadline or stops removing them.

`map_git` calls `map_git_with`, which takes the process start as a parameter.
The test passes a recording one that starts nothing. It was run red with the
early return removed, and red again with the `env_remove` loop removed.

The suggested sleeping stub `git` on `PATH` was not used: by the code path,
without the early return `recv_timeout(0)` still returns `None` at once and
the child is killed, so the stub cannot tell the two apart.

Plan: `docs/plans/2026-12-08-map-git-test-tidy.md`. Release: greenbelay
6.26.2, cut after this PR merges.
