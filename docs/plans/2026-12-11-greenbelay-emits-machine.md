---
status: done
branch: prog/blue-factory/t77-greenbelay-emits-machine
repos: [greenbelay]
adrs: [ADR-0090]
ticket: blue-factory:blue-factory/t77-greenbelay-emits-machine
plan-id: p-01M9H7MEZ1V53SVVY2WX6951TY
---
# Greenbelay emits machine

## Review panel

👉 **Decide:** none — approve if a 32-byte salt in the data directory, hashed, is the right install identity.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, lang:rust, unix, tui (sonnet-5-5).
**Changed by review:** atomic salt creation (temp file, sync, `hard_link`); fail-closed randomness; directory made first; docs contents and manual check.
**Verdicts:** round 1 four approve-with-changes; round 2 four approve-with-changes (low/medium only); 9 carried; words 281 → 418 (×1.49, fixes to wrong statements); remove 0, merge 0.

📄 Full reviews: [2026-12-11-greenbelay-emits-machine.reviews.md](2026-12-11-greenbelay-emits-machine.reviews.md)

## Goal

A `harness.load` beacon carries `machine`, `sha256:` of a random salt that
greenbelay makes once per install and keeps in its data directory. The
collector can then count installs, never hostnames. The bridge (t76) already
keeps the field, so it is safe to ship.

## Non-goals

No hostname, username or hardware id feeds the value. No change to `fire`
beacons. No new consent switch: the salt is only touched once beacon consent
holds.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: no output change)

## Behaviour

- After consent holds, `load` reads `machine.salt` in the data directory
  (beside `beacons.jsonl`). If absent it creates the data directory (0700), makes
  32 random bytes with `read_exact` on `/dev/urandom` (no clock or pid
  fallback), writes them to a 0600 `create_new` temp file in the data
  directory, `hard_link`s it to `machine.salt` (`AlreadyExists` means a
  concurrent winner: read theirs), removes the temp, and reads back. No reader
  ever sees a partial salt. The code is `#[cfg(unix)]`.
- `machine` is `sha256:` + hex of SHA-256 of those 32 bytes. Stable across
  sessions; a deleted salt gives a new value.
- A salt that is a symlink, is not exactly 32 bytes, cannot be read or
  created, or whose randomness is unavailable: `machine` is omitted
  (machine unknown), the load is still written, nothing is overwritten.
- No consent: no salt file is created.
- The vendored contract moves to governance-contract `v0.3.0`.
- `docs/configuration.md` "Beacons" says, in plain text: `machine` is a hash of
  a random salt, never a hostname; where `machine.salt` lives; the
  copy-pasteable reset `rm ~/.claude/greenbelay/machine.salt` (effective from
  the next session; the file must not be synced between hosts); and that
  `machine` is omitted when the salt is unusable, which deleting the file
  repairs.

## Phases

- [x] Phase 1 — salt, field, tests, docs: `crates/greenbelay-guard/src/beacon.rs`, `tests/beacons.rs`, `tests/fixtures/beacon-contract/PIN`, `tests/fixtures/beacon-contract/harness-beacon.schema.json`, `tests/fixtures/beacon-contract/harness-beacon.conformance.json`, `docs/configuration.md`, `src/hook.rs`, `CHANGELOG.md` (no `changes/` directory here)

## Verification

- Test: two sessions on one data directory carry the same `machine`; after
  deleting `machine.salt` the next load carries a different one.
- Test: no consent leaves no `machine.salt`; a wrong-sized salt omits the field.
- Test: 8 threads on an empty, missing data directory end with one salt, no temp file and one `machine` value.
- Manual: with consent on, run greenbelay twice on a fresh data directory; both loads carry the same `machine`, `machine.salt` is 32 bytes mode 0600, and `sha256sum machine.salt` equals the value.
- Test: every load passes `check_beacon` and the v0.3.0 conformance battery.
- `cargo test` passes.

### Observed

- Manual (fresh data dir, two hooks): both loads carry `sha256:8b70233e…90ac`; `machine.salt` 32 bytes mode `-rw-------`; `shasum -a 256 machine.salt` gives `8b70233e…90ac`; no temp file left.
- `cargo test --test beacons`: 33 passed (after review fixes), including the 8-thread race, delete-resets, no-consent, wrong-size (5 and 33 bytes), symlink and FIFO salts, failed randomness, and the v0.3.0 battery's `machine` cases, valid and refused.
- Full `cargo test` with the beacon variables unset: green (a shell with `GREENBELAY_BEACONS=on` fails two unrelated doctor tests; with them unset `--test doctor` passes 40).
- Reading the salt now accepts a regular file only (a symlink, FIFO or device is omitted).
- `cargo clippy --all-targets`: clean.

## Implementation review

- implementation-review: round 1 approve-with-changes, delta approve-with-changes (low). Fixed: refused battery cases, `machine` as a `load_line` argument, plan file list, Observed counts. deliberate: no deadline on the FIFO test (CI timeout catches a hang).
- backend: round 1 approve-with-changes; delta approve. Added the 33-byte case and the crash note in the docs.
- lang:rust: round 1 approve-with-changes; delta approve. deliberate: failures stay `None` (beacons print nothing, ADR-0090); no `O_NOFOLLOW` (no libc dependency).
- unix: round 1 approve-with-changes (FIFO hang); delta approve. Fixed with a regular-file check and a test.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,unix,tui body-sha=99f5cdcec391 -->
