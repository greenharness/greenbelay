+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Find why four worktree signal tests fail in a queued background run

## Question

From t89 (PR #598). Four signal tests in `tests/worktree.rs` failed in a queued background full-workspace run and passed when run in the foreground: `cargo test --test worktree` passed 35 of 35 on its own. The cause is not known. Find out whether the slot environment (a background run, its load or its signal delivery) or a real flake causes it, then make the tests reliable, or record why no change is needed.

## Look at

- `tests/worktree.rs`: the signal tests, starting near line 799 (the helper that sends `signal` to a child) and the named tests at lines 1025 and 1037 (`a_sigint_during_start_fetch_stops_the_group_and_dies_by_the_signal`, `a_sigint_during_finish_fetch_stops_the_group_and_dies_by_the_signal`). The other two failing tests are in the same signal group; list them from the test names in the file.
- The failure output of a full `cargo test --workspace` run in the background, if one is kept; otherwise reproduce it by running the workspace tests in the background the same way.
- The likely cause, from ornery-bluff (PR #644): the tests fail when the background run ignores SIGINT, since a child inherits the ignored disposition. The candidate fix resets SIGINT to the default before exec, as `tests/review_brief.rs` does.

## Answer looks like

A written cause for the background-only failure, with the evidence (a run that fails in the background and a comparison run in the foreground). Either the tests are made to pass under the background run without weakening any assertion, or the Resolution records that the failure is environmental and names the condition that triggers it. `cargo test --workspace` passes in the background run, and `cargo test --test worktree` still passes 35 of 35.
