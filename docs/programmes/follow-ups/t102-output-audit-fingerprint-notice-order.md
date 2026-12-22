+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Print the audit-complete notice after the audit output

## Question

From t96 (PR #616). In `output-audit --fingerprint`, the "the audit above is complete" notice prints before the audit, so on a terminal the audit appears below it. Print the notice after the audit output, so the wording matches the order the person reads.

## Look at

- `src/main.rs` (the `output-audit --fingerprint` path that prints the notice)
- `tests/output_audit_fingerprint.rs`

## Answer looks like

The notice is printed after the audit output on stdout, and a test asserts the order (the notice line follows the last audit line). `cargo test --workspace` passes.
