+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Check the t102 notice-order tests fail on the pre-fix code

## Question

From t102 (PR #632). Its two notice-order tests (the notice line comes last, for a baseline and for an unwritable sidecar) and the Linux-only `/dev/full` test were never run against the code before the fix. Nobody has seen them fail, so they may pass without pinning the order.

## Look at

- `tests/output_audit_fingerprint.rs` (the two order tests and the `/dev/full` test)
- the `output-audit --fingerprint` path in `src/main.rs`, and the plan `docs/plans/2026-12-23-fingerprint-notice-after-audit.md`

## Answer looks like

On a worktree from the commit before #632's fix, the new order tests fail, and the `/dev/full` test fails too. Each failure is recorded in the report with the command and its output. A test that still passes there is reported, with the reason, as a weak test to tighten.

## Resolution

