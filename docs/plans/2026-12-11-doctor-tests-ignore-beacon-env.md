---
status: done
branch: prog/blue-factory/t82-greenbelay-tests-ignore-beacon-env
repos: [greenbelay]
adrs: []
ticket: blue-factory:blue-factory/t82-greenbelay-tests-ignore-beacon-env
---
# Doctor tests ignore the beacon environment

## Goal

`tests/doctor.rs` passes whether or not the shell sets `GREENBELAY_BEACONS`
and `GREENBELAY_BEACONS_ENDPOINT`. Since t44 every Claude Code session on this
Mac sets both, and three migration tests failed there on an extra
`beacons: on` line.

## Non-goals

No change to the binary or to `tests/beacons.rs`, which sets what it needs.

## Code review

- greenbelay: none — a test-only change that clears two environment variables.

## Phases

1. `tests/doctor.rs`: every spawn of the greenbelay binary clears both variables.

## Verification

| Input | Expected | Actual |
| --- | --- | --- |
| base `33cf4fd2`, `GREENBELAY_BEACONS=on` and `GREENBELAY_BEACONS_ENDPOINT=https://beacon.daddyshome.fr` set, `cargo test` | the failure the ticket names | `--test doctor` is the only failing target: `a_leftover_of_the_old_names_is_a_failing_finding`, `doctor_lists_each_thing_the_migration_left_with_its_fix_and_changes_nothing` and `doctor_on_a_migrated_tree_has_nothing_to_report` fail on an extra `beacons: on` line |
| this branch, both variables set, `cargo test --test doctor` | all pass | exit 0 |
| this branch, `env -u GREENBELAY_BEACONS -u GREENBELAY_BEACONS_ENDPOINT cargo test --test doctor` | all pass | exit 0 |

## Decision log

- 2026-12-11: no `## Review panel`: a test-only change of 22 lines under an approved programme; one implementation review at F4b.

## Implementation review

- implementation-review (opus): approve-with-changes. Finding 1 (verification record) fixed above. Finding 2 (a helper instead of 11 copied lines): `deliberate: a 22-line test fix; a helper would rewrite every spawn site.` Beyond doctor.rs, the full run showed no other failing target.
