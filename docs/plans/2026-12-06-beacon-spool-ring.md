---
status: active
branch: prog/blue-factory/t43-greenbelay-spool-ring
repos: [greenbelay]
adrs: []
ticket: blue-factory:blue-factory/t43-greenbelay-spool-ring
---
# The beacon spool is a ring of generations greenbelay prunes

## Goal

A collector's filelog receiver ships `beacons.jsonl*` and deletes nothing:
greenbelay owns the life of its spool (blue-factory t42).

## Decisions

- Rotate at 1 MiB; keep 4 rotated generations (`.1` newest to `.4`); the
  rotation deletes `.4`, renames `.3`→`.4` … `.1`→`.2`, then live→`.1`, oldest
  first, all under the existing append lock. At most 5 MiB on disk.
- **One bound, by size, and why:** a size bound is a hard disk ceiling with no
  clock read on the hook's hot path; an age bound would drop beacons on a
  machine that is merely quiet, and is the operator's to ask for. Not added.
- A beacon is no longer dropped for room (`Dropped::Full`, the 2 MiB cap and
  the sender's `.1` removal contract go). Lock contention still drops.
- `doctor` reports `N rotated generations, oldest <age>` (age since the oldest
  file was last written, which is its rotation), never `spool full`.
- No verdict changes: the write stays after the verdict, errors stay silent.

## Phases

- [x] Phase 1 — ring in `beacon.rs`, `doctor` line, tests, `docs/configuration.md`, CHANGELOG
- [x] Phase 2 — t10 scenario F with the ring's rename scheme, real collector (otelcol-contrib 0.165.0): rename `.1`→`.2` while it runs and after `kill -9`
- [ ] Phase 3 — release; the ticket's Resolution lands in blue-factory, same branch name
