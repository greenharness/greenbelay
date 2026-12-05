---
status: open
branch: prog/blue-factory/t41-beacon-schema-validation-in-ci
repos: [greenbelay]
adrs: []
ticket: blue-factory:blue-factory/t41-beacon-schema-validation-in-ci
---
# Validate emitted beacons against the pinned schema in CI

## Goal

CI fails when a `harness.load` or `harness.fire` line greenbelay emits violates
the governance-contract harness-beacon schema, and the contract's `rules_sha`
vectors (already in its battery, contract #4) pass greenbelay's own test.

## Non-goals

- A validator in the hook or in the shipped crates (dev-only, own workspace).
- Changing the beacon shape.

## Phases

- [x] Phase 1 — pin schema, conformance battery and PIN (contract 0fc2679) under `tests/fixtures/beacon-contract/`
- [x] Phase 2 — `beacon::rules_sha_of` pure core; `tests/beacons.rs` runs every `rules_sha_vectors` entry
- [x] Phase 3 — `tools/beacon-schema` (own cargo workspace, jsonschema Draft 2020-12, formats on): battery cases plus real hook output; CI job `beacon-schema`
- [x] Phase 4 — CHANGELOG (Unreleased); the ticket Resolution lands in blue-factory on the same branch name, after this merges

## Verification

- `cargo test --locked --test beacons rules_sha`: 3 passed (incl. every `rules_sha_vectors` entry matches text and hash).
- `cd tools/beacon-schema && cargo test --locked`: 2 passed (battery cases judged as expected; the real `harness.load` and a `harness.fire` with `tool_use_id=toolu_01AbC` validate with zero errors).
