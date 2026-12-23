---
status: active
branch: prog/follow-ups/t103-sidecar-damage-remedy-at-write
repos: [greenbelay]
ticket: greenbelay:follow-ups/t103-sidecar-damage-remedy-at-write
plan-id: p-01MAGT103SIDECARREMEDYWRITE0
---
# Give a write-time sidecar damage the same remedy

## Goal

A sidecar found damaged at write time (`WriteError::Damaged`) prints the same
remedy command (`rm <sidecar> && <rerun>`) as one found damaged before the run.

## Non-goals

No change to exit codes, the audit output, or the pre-run wording.

## Phase 1

1. Add `output_fingerprint::damaged_remedy(path, rerun)` returning the shared
   text `to start a new baseline (this discards the recorded runs): rm <path> && <rerun>`.
2. Use it in `src/main.rs` for `Error::Damaged` and, appended to the
   `not recorded (...)` note, for `WriteError::Damaged`.
3. Unit test for the helper in `output_fingerprint.rs`; an integration test
   in `tests/output_audit_fingerprint.rs` for the pre-run line.

## Verification

`cargo test --workspace` passes; the write-time note carries the remedy line.
