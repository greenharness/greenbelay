---
status: active
branch: prog/blue-factory/t90-spool-ring-outage-bound
repos: [greenbelay]
adrs: []
ticket: blue-factory:blue-factory/t90-spool-ring-outage-bound
---
# Size the beacon spool ring for a long weekend

## Goal

A sender that is down for a long weekend loses no beacon (blue-factory t90).

## Decisions

- **Grow the ring, keep the bound by size.** t39 measured about 0.44 MB an hour
  on a busy laptop (4,996,258 bytes over 11.2 hours). The ring of four 1 MiB
  generations plus the live file held about 11 hours. Thirty-two generations
  plus the live file is at most 33 MiB on disk and covers about 75 hours (3
  days) at that rate, so a Friday evening to Monday morning outage loses
  nothing. A size bound stays a hard disk ceiling and reads no clock on the
  hook's path (t43's reason); an age bound would still be the person's to ask for.
- Rotation cost: one rename per generation, once per 1 MiB written (about every
  2.3 hours), under the existing lock.
- `doctor` says the ring's capacity beside the count and the age of the oldest,
  so the line states how far back the ring reaches now and how far it can.

## Loss bound (documented in `docs/configuration.md`)

| Outage at 0.44 MB/h | Lost |
|---|---|
| up to about 75 hours | nothing |
| 4 days | the oldest 21 hours |
| 7 days | the oldest 93 hours |

A heavier machine shortens the cover in proportion.

## Steps

1. `GENERATIONS` 4 → 32; docs, changelog, the module comment.
2. `doctor`: `N rotated generations (keeps up to 32), oldest <age>`.
3. Adapt the ring test to the constant; add a test that a full 32-generation
   ring rotates and deletes only `.32`.

## Verification

- Input: a full 32-generation ring (generation `k` is `1000*k` bytes) and a live
  file past 1 MiB, one denied-Bash hook. Expected: `.1` is the old live file,
  `.k` is the old `.(k-1)` for every k to 32, no `.33`, the hook's verdict
  unchanged, `doctor` says `32 rotated generations (keeps up to 32), oldest`.
  Actual: `cargo test --test beacons` 33 passed.
- `cargo test -p greenbelay-guard`: 1078 passed.

## Code review

backend
