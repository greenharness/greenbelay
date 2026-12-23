+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: `output-audit --fingerprint` prints its notice on stderr after the audit is written, so it reads below the audit on a terminal; tests merge the two streams and assert the order.

The notice stays on stderr (stdout is byte-identical with and without the flag, a
tested contract). When stdout fails for another reason than a closed pipe, the
held notice is still said, without "the audit above is complete". See
`docs/plans/2026-12-23-fingerprint-notice-after-audit.md`.
