+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# output-audit --fingerprint's write-failure notice prints before the audit

## Question

When the sidecar write fails, `greenbelay output-audit --fingerprint FILE` prints "not recorded (…); the audit above is complete" before the audit's own output on a terminal, so the audit appears below the notice and "above" is wrong. Successful runs print no "above" wording. Print the notice after the audit, or reword it so it does not point above. Found in t96's session (PR #616).

## Look at

- `src/main.rs` (the `output-audit --fingerprint` path and its completion notice)
- `tests/output_audit_fingerprint.rs`

## Answer looks like

A test forces a sidecar write failure and pins that the notice prints after the audit output (or no longer says "above"); `cargo test --workspace` passes.
