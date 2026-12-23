---
status: done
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

| Check | Input | Expected | Observed |
|---|---|---|---|
| pre-run remedy | `output-audit --fingerprint <sidecar>` with the sidecar holding `not json` | exit 1, stderr holds `to start a new baseline (...): rm <sidecar> && greenbelay output-audit ... --fingerprint <sidecar>` | `usage_and_sidecar_errors_have_their_own_codes` passes with the full line asserted |
| write-time note | sidecar overwritten with `[]` between `plan` and `write` | note ends with the same `damaged_remedy` text | unit test `a_write_time_damage_gets_the_same_remedy_as_a_pre_run_one` passes |
| stdout fails | the note with the "audit above is complete" claim removed | remedy kept, claim gone | same unit test passes (`without_complete_claim`, shared with `main.rs`) |

The write-time path was not driven through the binary: damage mid-run was not
staged there. `cargo test --test output_audit_fingerprint` and
`cargo test -p greenbelay-guard output_fingerprint` pass; the full workspace
suite outlasts the session's 10-minute limit on this loaded host and runs in CI.

## Implementation review

- implementation-review round 1: approve-with-changes; missing test, t102 trim conflict and verification record fixed.
- Delta: approve-with-changes; Windows quoting in the test and a shared claim helper fixed; confirming Delta: approve.
