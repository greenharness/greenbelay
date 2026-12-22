---
status: active
branch: prog/follow-ups/t97-output-fingerprint-probe-coverage
repos: [greenbelay]
ticket: greenbelay:follow-ups/t97-output-fingerprint-probe-coverage
plan-id: p-01MAFPAE0DJW2ENCWC497GA51W
---

# Output-audit probes: one per reported class

## Review panel

👉 **Decide:** none — approve if one forced rebaseline is worth a probe for every reported class.
📍 greenbelay · 2 phases · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet), codex.
**Changed by review:** goal limited to probed classes; `main.rs` uses `DumpShape::ALL`; same-counts check on real transcripts.
**Verdicts:** 4 approve, codex approve-with-changes; 1 carried; words 551 → 643 (×1.17); remove 0, merge 0.

## Picture

```
 class the audit reports          probe today    after this plan
 -----------------------          -----------    ---------------
 5 shapes, dumps alone                 5                5
 whole-one   (mixed output)            2                2
 whole-many  (mixed output)            0                1
 window      (mixed output)            0                1
 window-many (mixed output)            0                1
 mixed       (mixed output)            0                1

 class added in code, no probe:   test passes    test fails, names it
```

Today four of the ten dump classes have no probe, after this plan each has one and a test holds it.

## Goal

A change of the dump classifier that moves a probe's class moves the recipe
fingerprint, every reported class has a probe, and a class added without a probe fails a test (ticket t97).

## Non-goals

- No claim of full coverage: the table stays a sample. A change inside a
  class that no probe exercises (one more reader program) is still unseen,
  and the `holds-until` comment keeps saying so.
- No change to what a command is classified as, nor to the audit's output.
- No write to the 2026-W51 sidecar: the next recount rebaselines it.

## Code review

- greenbelay: backend, lang:rust (unix, tui left out: no output, flag or exit code change)

## Stock option

None taken: `strum`'s `EnumIter` lists an enum's variants, but the crate has no such dependency and a ten-line `macro_rules!` does it.

## Behaviour

- `PROBES` gains four commands, one for each mixed-output class with none:
  whole-many, window, window-many and mixed.
- The list of variants is written once: a small `macro_rules!` declares the
  enum and its `ALL` together, for `Kind`, `DumpShape` and `DumpOutput`, so a
  new variant cannot be left out of `ALL`. `Kind::ALL` keeps its order and
  its values; only its declaration moves.
- The coverage test asks `dump_class` for each Bash probe and compares whole
  classes (shape and output). Today's test looks for a text fragment, so
  `window-many` counts as `window`, and `whole-one (mixed output)` as `whole-one`.
- The fingerprint of `output-audit --fingerprint` changes once: a recount
  over a sidecar written by an earlier build is refused (exit 3) until it is run
  with `--rebaseline`. The PR body and the changelog say so, and that no
  command is classified differently: only the probe table moved, so the
  rebaseline is safe and runs on either side of it stay comparable.

## Phases

- [ ] Phase 1, in `crates/greenbelay-guard/src/output_audit.rs` and
  `crates/greenbelay-guard/src/output_fingerprint.rs`, plus `src/main.rs`
  (`the_dumps_table_fits_80_columns` iterates `DumpShape::ALL` instead of its
  hand list): the macro and the three
  enums, the four probes, the comment of `PROBES`, and the coverage test
  through a helper `unprobed(table)` that returns the names of the reported
  kinds and dump classes with no probe (`Kind::Unmatched` excepted: the
  scanner sets it, `Kind::of` never does). A second test removes every probe of a
  class, for each reported kind and dump class in turn, and expects the result
  to contain that class's name (other names may come with it).
- [ ] Phase 2, in `CHANGELOG.md` and
  `docs/programmes/follow-ups/t97-output-fingerprint-probe-coverage.md`: the
  release note, the Resolution and `status = "closed"`.

## Verification

- `cargo test --workspace --all-features` passes and workspace clippy is clean.
- A temporary sixth `DumpShape` variant, with its name and no probe, makes the
  coverage test fail and name it; then it is removed.
- Piloted run: a sidecar written by a build of `origin/main` over an empty
  transcripts directory, then read by the worktree build: exit 3, stdout
  empty, stderr names `script` and `--rebaseline`; again with `--rebaseline`:
  exit 0; again without it: exit 0. The sidecar is byte-identical after the
  refusal.
- `output-audit --json` over the same real transcripts and window gives the same
  counts from both builds.

## Rollback

Revert the merge commit; a sidecar written or rebaselined by the new build needs `--rebaseline` once more.

## Decision log

- 2026-12-22: `Kind` takes the macro too, since `ALL` feeds the recipe's
  `kinds`, decided-by: agent (ADR-0080).

## Full reviews (reference)

Round 1: backend (36k, 82 s), lang:rust (29k, 59 s), tui (23k, 31 s) and unix (32k, 41 s)
all approve-with-changes; every finding applied. Round 2: all four approve (backend 30k,
lang:rust 18k, tui 14k, unix 15k), no new finding. Codex: approve-with-changes, one medium,
carried into implementation: the existing sensitivity test changes the command text, itself
hashed, so nothing shows that a changed classifier answer alone moves `script`; add that
check with `PROBES` unchanged.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix,codex body-sha=ac45164954f7 -->
