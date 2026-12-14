---
status: active
branch: prog/blue-factory/t89-sessionstart-load-cost
repos: [greenbelay]
ticket: blue-factory:blue-factory/t89-sessionstart-load-cost
---
# Cut what harness.load adds to SessionStart

## Goal

With beacons on, a SessionStart costs about +38 ms CPU more than with them
off (t39: +32 ms CPU mean, +176 ms wall p50 on a loaded laptop). The owner's
line is +5 ms. This plan names the step that carries it, removes the part
that is waste, and re-measures with the same paired replay.

## Profile (taken before any change, release build of origin/main)

`git` spawns are the same in both arms (17 calls each, checked with a PATH
shim), so consent and the config snapshot are not the difference: the off
arm pays for the snapshot too. Timers inside `beacon::load` (68 rules):
consent 52-57 ms (the shared snapshot spawns), `Inventory::collect` stance
resolution 147-155 ms wall, `rules_sha` 0.2 ms, `machine_id` 0.3 ms,
`load_line` 0.4 ms, `append_line` 1-16 ms. The stance resolution is the
step that scales with the work added by the beacon: 68 rules, each reading
about six config keys through `gitconfig::lookup`.

## Change (greenbelay, one PR)

In `crates/greenbelay-guard/src/gitconfig.rs`:

1. `migration_done()` (an env read, two path builds and a `stat`) ran for every
   absent key, about 200 times in an inventory. It is asked once per
   process and reset by `forget()`.
2. `effective_key`, `lookup` and `values_in` built a `canonical()` String for
   every key of the snapshot on every lookup. `same_key(a, b)` compares in
   place with no allocation; a test pins it equal to `canonical(a) == canonical(b)`.

No change to what a stance resolves to, to the spool line, or to consent.

## Verification

- `cargo test` for the guard crate (gitconfig tests, `tests/beacons.rs`,
  `tests/stance_scope.rs`).
- 60 paired SessionStart calls, on versus off, base binary against the
  changed binary, CPU from `getrusage` of the children; then 200 per arm.
- The figures, and the reason if +5 ms is not reached, go in the ticket's
  Resolution in blue-factory.

## Out of scope

Caching the inventory across sessions; changing consent; the git spawns the
off arm already makes.
