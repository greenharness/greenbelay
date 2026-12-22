+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# output-audit sidecar: typed write errors, I/O placement, symlinks

## Question

From t87 (PR #595), three optional hardening points on the fingerprint sidecar it left:

1. `Plan::write` returns untyped errors; give it a typed error so the caller can tell a refusal from an I/O failure.
2. The sidecar file I/O lives in the guard library (`greenbelay-guard`); move it to the binary side, or say here why it stays.
3. Confirm a sidecar path that is a dangling symlink is replaced, not written through (accepted for now, untested).

## Look at

- `crates/greenbelay-guard/src/output_fingerprint.rs`
- `src/main.rs`
- `tests/output_audit_fingerprint.rs`

## Answer looks like

A test that a dangling-symlink sidecar ends as a regular file and the symlink target is untouched (or the behaviour is fixed so it does); `Plan::write` with a typed error; the I/O moved or a one-line reason it stays. `cargo test --workspace` passes.

## Resolution

gist: `Plan::write` returns a typed `WriteError`, and a dangling-symlink sidecar is tested as replaced, not written through.

1. `WriteError` has `Changed`, `Damaged`, `Read` and `Write`; its text is what was printed before.
2. The sidecar I/O stays in `greenbelay-guard`: re-read, judge and rename are one invariant of `Plan::write`.
3. A dangling-symlink sidecar ends as a regular file and its target is not created (unit test); the behaviour did not change.

The CLI unwritable-directory test now probes for root before the run, not from the binary's exit code, and also checks `--json`.
