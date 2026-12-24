+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: an integration test now damages the sidecar while the binary runs; the write-time remedy line equals the pre-run one.

The unit test was not enough: only the binary shows that `src/main.rs` hands
`write_failure_note` the same path and the same `rerun("")` as the pre-run
refusal. `a_sidecar_damaged_during_the_run_gets_the_pre_run_remedy` in
`tests/output_audit_fingerprint.rs` (unix only) makes the sidecar a symlink
to FIFO `a`, which answers the binary's first read with a good document, moves
the link to FIFO `b` before `a` closes, and answers the second read with `[]`.
It asserts exit 1, the audit on stdout, `not recorded (… is not a JSON
object); the audit above is complete; …`, a remedy equal to the pre-run one,
and `b` still a FIFO (nothing written). Passing `rerun("--rebaseline")` at the
write-time call site makes it fail; 50 of 50 repeated runs passed. Plan:
`docs/plans/2026-12-24-write-time-damage-through-binary.md`.
