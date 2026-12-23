+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Run the workspace test suite locally for the t102 notice order

## Question

From t102 (PR #632). The local `cargo test --workspace` run did not finish on the host because the slot queue stalled, so CI ran the suite instead. The t102 Answer asks for `cargo test --workspace` to pass, and no local run has recorded it.

## Look at

- the slot queue (`greengate slot run`) and the workspace test command in AGENTS.md
- `tests/output_audit_fingerprint.rs`

## Answer looks like

`cargo test --workspace` run on the host of a worktree from `origin/main` (after #632), finishing with exit 0 and its summary line recorded in the report. If the slot queue stalls again, the report says so and gives the queue's state, rather than a pass.

## Resolution

