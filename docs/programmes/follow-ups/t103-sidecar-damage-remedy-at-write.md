+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Give a write-time sidecar damage the same remedy as a pre-run one

## Question

From t96 (PR #616). A sidecar found damaged before the run prints a remedy command, but a sidecar found damaged at write time (`WriteError::Damaged`) gives none. Print the same remedy command on the write-time path, so the person can recover the same way in both cases.

## Look at

- `crates/greenbelay-guard/src/output_fingerprint.rs` (`WriteError::Damaged` and the pre-run damage message)
- `tests/output_audit_fingerprint.rs`

## Answer looks like

A write-time damaged sidecar prints the same remedy line as the pre-run case, and a test covers that message. `cargo test --workspace` passes.

## Resolution

gist: a write-time damaged sidecar prints the same `rm <sidecar> && <rerun>` remedy as the pre-run case (shared `damaged_remedy`); unit tests cover the note and the stdout-failure trim, an integration test pins the pre-run line.
