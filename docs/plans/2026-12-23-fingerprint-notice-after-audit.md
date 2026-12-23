---
status: active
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

`cargo test --workspace` passes; the new test fails before the change.

## Code review

greenbelay: none — one reordering of two prints in one function.
