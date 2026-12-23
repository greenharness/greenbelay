+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Give the worktree tests that are not about the timeout a longer fetch deadline

## Question

From t97 (PR #625, its session's leftovers). `a_refused_worktree_add_carries_git_stderr_in_detail` in `tests/worktree.rs` is flaky under load: its 1-second `git fetch` deadline can expire before git writes the refusal it asserts on, so the test sees a timeout instead of the git stderr.

Give the tests that are not about the timeout a longer deadline, so that only the timeout tests depend on a short one, and keep the timeout tests as they are.

## Look at

- `tests/worktree.rs`: `a_refused_worktree_add_carries_git_stderr_in_detail` and the fetch deadline it sets.
- t65 and t71 (closed) for the worktree verbs' timeout and failure-detail paths.

## Answer looks like

Every worktree test whose subject is not the timeout runs under a deadline long enough not to expire on a loaded host, and `a_refused_worktree_add_carries_git_stderr_in_detail` passes on repeated runs under load (for example `cargo test` run alongside a busy background job, several times).
