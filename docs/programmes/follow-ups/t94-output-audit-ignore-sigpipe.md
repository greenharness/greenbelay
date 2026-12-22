+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: `output-audit` keeps SIGPIPE ignored, so a closed stdout exits 0 with the sidecar written; its help, notes and errors no longer panic on a closed stream.

`Sub::OutputAudit` joined the commands that keep SIGPIPE ignored in `src/main.rs`; the stderr writes of the command (and the migration note before it) go through `stderr_quietly`, `--help` treats only `BrokenPipe` as success. The closed-reader tests close the pipe before the spawn, assert exit 0 and the recorded run, and cover `--help`, both streams closed, a usage error (2), a refusal (3) and, on Linux, `--help` into `/dev/full` (1). No other command changed. Plan: `docs/plans/2026-12-22-output-audit-ignore-sigpipe.md`.
