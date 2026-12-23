+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Drive the write-time damaged-sidecar path through the binary

## Question

From t103 (PR #636). The write-time damaged-sidecar remedy is pinned only by a unit test that damages the sidecar between planning and writing. Drive the real path through the binary: damage the sidecar mid-run, then check that the write-time output prints the same `rm <sidecar> && <rerun>` line the pre-run case prints. Decides whether the unit test is enough or an integration test is needed.

## Look at

- `crates/greenbelay-guard/src/output_fingerprint.rs` (`WriteError::Damaged`, `damaged_remedy`)
- `tests/output_audit_fingerprint.rs`

## Answer looks like

An integration test damages the sidecar while the binary runs and asserts the write-time remedy line matches the pre-run one, or a note records why the unit test suffices. `cargo test --workspace` passes.
