---
status: active
branch: prog/blue-factory/t89-sessionstart-load-cost
repos: [greenbelay]
ticket: blue-factory:blue-factory/t89-sessionstart-load-cost
plan-id: p-01M9S2Q292SZ1B2QS2266RE26W
---
# Cut what harness.load adds to SessionStart

## Review panel

👉 **Decide:** none — approve if cheaper config lookups and a kept shadow seed are the whole fix.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, lang:rust, unix, tui (sonnet-5-5).
**Changed by review:** a second cause named (shadow seed re-read); memo reset after migrate; verification gets output identity, a pass line and a stop rule.
**Verdicts:** round 1 four approve-with-changes; round 2 backend and rust approve-with-changes (low/medium only); 5 carried into implementation (seed test, migrate test, per-path seed key).

## Picture

```
SessionStart hook
  heartbeat, sweeps ........ same in both arms
  emit_load_beacon
    consent (git snapshot) . shared with the off arm
    Inventory::collect ..... 68 rules x ~6 lookups  <- carries the cost
      gitconfig::lookup .... key compare + migration stat
      shadow::drops ........ seed file open/read per rule
    spool append ........... small
```

The picture shows where `harness.load` spends SessionStart time; the marked step is the one this plan shortens.

## Goal

With beacons on, a SessionStart costs about +38 ms CPU more than with them
off (t39: +32 ms CPU mean, +176 ms wall p50 on a loaded laptop). The owner's
line is +5 ms. This plan names the step that carries it, removes the part
that is waste, and re-measures with the same paired replay.

## Profile (taken before any change, release build of origin/main)

`git` spawns are the same in both arms (17 calls each, checked with a PATH
shim), so consent and the config snapshot are not the difference: the off
arm pays for them too. Timers inside `beacon::load` (68 rules, 200-call
steady-state loop in one process, base binary on a loaded laptop):
`Inventory::collect` 110-115 ms per call, `consent` 0.3-0.5 ms,
`append_line` 0.4-1.4 ms, `rules_sha`, `machine_id` and `load_line` under
1 ms each. A `sample` of the repeated loop shows the time in `open`, `stat`
and `close`, not in git or in hashing. The inventory resolves a stance for
all 68 rules, and each resolve:

- reads six config keys through `gitconfig::lookup`, which asked
  `migration_done()` (env, two path builds, a `stat`) for every absent key
  and built a `canonical()` String per snapshot key per lookup;
- for a rule with a `greenbelay.<id>.shadow` rate (this machine sets 0.1 on
  many), `shadow::drops` ran `seed_in`: `create_dir_all`, a failing
  exclusive `open`, then `open`, `read`, `close` of the same seed file.

## Phases

- [x] Phase 1: cheaper lookups in `crates/greenbelay-guard/src/gitconfig.rs`,
  the seed kept in `crates/greenbelay-guard/src/shadow.rs`, one PR.

1. `migration_done()` is asked once per process (`memoised`, an atomic cell);
   `forget()` and the new `marker_changed()` reset it. The only in-process
   writers of the done-marker are `migrate` (both directions, in
   `crates/greenbelay-guard/src/migrate.rs`), and each now calls
   `marker_changed()`; `graduate` already calls `forget()`. Hooks are
   short-lived processes, so no other caller outlives a marker change.
2. `effective_key`, `lookup` and `values_in` compare keys with `same_key(a, b)`,
   which builds no String for the snapshot keys; a test pins it equal to
   `canonical(a) == canonical(b)` over keys that include empty segments.
3. `shadow::seed_kept(dir)` returns the seed after the first ask for a
   directory; a failure is not kept.

No change to what a stance resolves to, to the spool line, or to consent.
Rollback: revert the PR; nothing is written to disk by the change.

## Verification

- `cargo test -p greenbelay-guard` with default threads and with
  `--test-threads=1`. The memo's own test uses a local cell, so it needs no
  environment change; no test sets HOME or the done-marker through the
  process environment.
- Output identity: the base and the changed binary give byte-identical
  stdout, stderr, exit code and spool line (event id and time masked) for a
  SessionStart with beacons on.
- Paired replay, `bench.py` of t39 (`~/.claude/greenbelay/attestations/t39-beacon-measures/`)
  adapted to `getrusage` of the children: 60 pairs for the gate, then 200
  calls per arm. It prints n, CPU mean and p50 and wall p50 per arm.
- Pass: on-minus-off CPU mean at most 5 ms. If not reached, the figures and
  the remaining step go in the ticket's Resolution, and a follow-up ticket
  takes that step; this PR does not widen.
- The figures go in the ticket's Resolution in blue-factory. The machine was
  under load average 200-600 throughout, so the 200-call figure cannot be
  taken "idle" here and the Resolution says so.

## Non-goals

Caching the inventory across sessions; changing consent; the git spawns the
off arm already makes.

## Code review
- greenbelay: backend, lang:rust (unix, tui, architect left out: no output or contract change)

## Full reviews (reference)

Round 1: backend high (no estimate that two changes reach +5 ms; memo storage), lang:rust medium (memo untested; migrate writes the marker), unix medium (cache keyed on nothing; output identity), tui medium (output identity, replay command). Round 2: backend N1 migrate test, N2 reset after the write, N3 seed cache reset for tests; rust: seed_kept test. All carried into implementation or applied.

<!-- panel: repos=greenbelay -->
