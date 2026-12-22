+++
type = "task"
mode = "afk"
status = "open"
blocked_by = ["t101-output-audit-notice-order"]
repos = ["greenbelay"]
+++
# A sidecar damaged at write time names a remedy command, as the pre-run check does

## Question

When the output-audit sidecar is found damaged at write time (`WriteError::Damaged`, from t96 / PR #616), the error gives no remedy command. The same damage found before the run does. Give the write-time error the same remedy command the pre-run check prints.

## Look at

- `crates/greenbelay-guard/src/output_fingerprint.rs` (`WriteError::Damaged` and the pre-run damage check)
- `src/main.rs` (how the write error is printed)
- `tests/output_audit_fingerprint.rs`

## Answer looks like

A write-time damaged-sidecar error prints the same remedy command as the pre-run check; a test pins the message; `cargo test --workspace` passes.
