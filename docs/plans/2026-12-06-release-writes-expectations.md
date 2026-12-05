---
status: open
branch: prog/blue-factory/t50-release-writes-expectations
repos: [greenbelay]
adrs: []
ticket: blue-factory:blue-factory/t50-release-writes-expectations
---
# The release job ships beacon-expectations.toml

## Goal

Every greenbelay release declares the beacons it expects, as an asset beside
the manifest, so blue-factory's `beacon_expect.py` can report each one.

## Non-goals

- Running `beacon_ticket.py` from the release (a GitHub runner cannot reach the
  in-cluster ticket-vision; the file only is written, the ticket is opened elsewhere).
- Changing `doctor` or the beacon schema.

## Phases

- [x] Phase 1 — `scripts/release-expectations.py` (write, check) and its test, wired into CI and `make lint`
- [x] Phase 2 — two steps in the release `publish` job: write the file into `dist/` before SHA256SUMS; check it against a second binary's `doctor --json`
- [x] Phase 3 (the Resolution lands in blue-factory, same branch name) — CHANGELOG line; the ticket's Resolution in blue-factory

## Verification

- Phase 1: `python3 -I scripts/test_release_expectations.py` → "Ran 7 tests … OK".
- Phase 2: workflow parses (`ruby -ryaml` load: ok). Open until a tag: the next release's asset passes `beacon_expect.py` (ticket blue-factory t50 stays the holder).
