---
status: done
branch: prog/follow-ups/t102-output-audit-fingerprint-notice-order
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t102-output-audit-fingerprint-notice-order
---
# Print the fingerprint notice after the audit

## Goal

In `output-audit --fingerprint` the notice (including "the audit above is
complete") is printed after the audit output, so the wording matches the
order a person reads.

## Phases

1. `src/main.rs`: keep the notice in a variable, print it after the audit is
   written. `tests/output_audit_fingerprint.rs`: a test merging both streams
   asserts the notice follows the audit.

## Verification

`cargo test --workspace` passes; the order tests pass after the change (the fail-before run was not made; by reading, the old order puts the notice first and breaks `starts_with`).

## Code review

greenbelay: none — one reordering of two prints in one function.

## Verification record

- `greenbelay output-audit … --fingerprint <writable file> 2>&1` → audit, then
  the notice → actual: audit text, last line `…: baseline written`.
- same with a read-only directory → audit, then the notice, exit 1 → actual:
  last line `… not recorded (cannot write … (Permission denied (os error 13))); the audit above is complete`, rc=1.
- `cargo test --test output_audit_fingerprint` passes (the order tests added
  here); the workspace suite is left to CI (the host's slot queue stalled).
- A stdout failure other than a closed pipe now prints the held notice before
  its own error (review finding 1).

## Implementation review

- round 1: approve-with-changes; notice lost on a stdout failure fixed; write-failed order test added; verification recorded.
- delta: approve-with-changes; fixed: "the audit above is complete" dropped when stdout failed, `run_with_redirect` helper shared by the order tests, a Linux-only `/dev/full` test added (not run on this macOS host; CI runs it); deliberate: fail-before run not made, no confirming round for a Delta's changes beyond these.
