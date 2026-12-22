+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# output-audit: ignore SIGPIPE so a closed reader exits 0

## Question

From t87 (PR #595). `greenbelay output-audit` dies of SIGPIPE when stdout closes before its first write, so its BrokenPipe path never runs in that case. The closed-reader test in `tests/output_audit_fingerprint.rs` was kept in its `sed 1q` form because a stricter rewrite failed on macOS CI for that reason, and the implementation reviewer called it weak (medium, left unfixed). Ignore SIGPIPE in this binary's output path (or the whole binary, if no other command relies on the default), then tighten the test.

## Look at

- `src/main.rs` (the `output-audit` dispatch)
- `crates/greenbelay-guard/src/output_audit.rs` (its writes and BrokenPipe handling)
- `tests/output_audit_fingerprint.rs` (the closed-reader test)

## Answer looks like

With stdout closed before the first write, `output-audit` exits 0 (or the documented BrokenPipe status) and writes the sidecar as on an open stdout; the closed-reader test asserts that exit status on Linux and macOS CI. No other command changes behaviour.
