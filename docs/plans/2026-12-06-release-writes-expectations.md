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

- [ ] Phase 1 — `scripts/release-expectations.py` (write, check) and its test, wired into CI and `make lint`
- [ ] Phase 2 — two steps in the release `publish` job: write the file into `dist/` before SHA256SUMS; check it against a second binary's `doctor --json`
- [ ] Phase 3 — CHANGELOG line; the ticket's Resolution in blue-factory

## Verification

- Phase 1: `python3 -I scripts/test_release_expectations.py` → OK (6 tests).
- Phase 2: workflow parses; the next tag's asset run through `beacon_expect.py`.
