---
status: active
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

`cargo test --test doctor` passes with both variables set and with both unset.

## Decision log

- 2026-12-11: no `## Review panel`: a test-only change of 22 lines under an approved programme; one implementation review at F4b.
