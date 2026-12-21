---
status: done
branch: prog/follow-ups/t87-output-audit-fingerprint
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t87-output-audit-fingerprint
plan-id: p-01MACECYNW53YSJPJZ8C83X6MM
---
# Fingerprint output-audit

## Review panel

👉 **Decide:** none — approve if a native Rust sidecar (not the Python helper) is the right wiring.
📍 greenbelay · 3 phases · next: Phase 1. Panel: backend, lang:rust, lang:python, tui, unix (sonnet).
**Changed by review:** window and source fixed strings; tool_version a layout marker; refusal, exit codes and write-failure text specified.
**Verdicts:** r1 5 approve-with-changes; r2 5 approve-with-changes (medium and low only); 25 carried; words 396 → 739 (×1.87, fixes to wrong or missing statements).

## Goal

A whole-file-dump recount compares weeks counted by different builds, and a
changed dump classifier cannot be seen. Add `--fingerprint FILE [--rebaseline]`
to `greenbelay output-audit`: it records the counting recipe in a sidecar and
refuses (exit 3, nothing written) a run whose recipe differs, unless
`--rebaseline`. Then save a second complete baseline week with its fingerprint.

## Non-goals

- No change to what `output-audit` counts or prints.
- No Python at runtime: the binary writes the sidecar itself.

## Picture

```
output-audit --fingerprint F
   -> audit -> recipe
   F absent : write baseline
   same     : append a run
   differs  : exit 3 (--rebaseline: keep both)
   corrupt  : exit 1
```

The sidecar F holds the recipe's hash; a changed recipe is refused.

## Phases

- Phase 1 — `crates/greenbelay-guard/src/output_fingerprint.rs`, registered in `crates/greenbelay-guard/src/lib.rs`.
  The recipe has the keys of `tools/measure_fingerprint.py`: `script`, `tool_version`, `source`, `schema`, `filters`, `window`.
  `window` is a fixed rule string and `source` names the transcript format, never a path: the since/until instants and roots go in each run's `coverage`, so successive weeks share a fingerprint.
  `tool_version` is a fixed marker of the recipe layout, not the crate version (a release must not force a rebaseline).
  `script` is `classifier:sha256:<digest>` of a fixed probe table of commands run through `dump_class`, `Kind::of` and `command_family`; the probes are a sample, and a test requires every `DumpClass` variant and `Kind` to be hit by a probe.
  `filters` hold `SUMMARY_BYTES`, the dump thresholds and the sorted kind list.
  Values are strings, integers and string lists only (no floats).
  Canonical JSON: keys sorted by an explicit recursive sort (`serde_json` has `preserve_order`), compact, non-ASCII unescaped; hashed with `greenbelay_guard::sha256`, no new dependency.
  The method and the sidecar shape match the helper, including `rebaselines[]` entries `{at, from:{fingerprint,recipe}, to:{fingerprint,recipe}}`; `script` differs, so fingerprints are not interchangeable with the helper's.
  Sidecar `{fingerprint, recipe, runs[{at,coverage}], rebaselines[]}`, written by temp file in the same directory, fsync, rename, existing mode kept.
  No lock (MSRV 1.85 has no std file lock): `write` reads the sidecar again and refuses (exit 1, `write-failed`) when it now holds another recipe than the one `plan` saw and not this run's own; two runs of one build may still lose a run entry, documented with a `holds-until:` marker.
  A run is recorded after the audit succeeds; a write failure prints the audit, warns on stderr and exits 1.
  A sidecar that is unreadable, lacks a key, has a non-list `runs` or `rebaselines`, or whose stored fingerprint does not match its recipe exits 1, naming the file and saying to remove it.
  `--rebaseline` on an absent or identical sidecar is a plain run.
- Phase 2 — `src/main.rs`: flags `--fingerprint FILE [--rebaseline]`; the flag is the only source of FILE.
  Exit codes: 0 ok, 1 runtime or sidecar error, 2 usage error (`--rebaseline` without `--fingerprint`, or with a value), 3 recipe mismatch; listed in the usage text (lines at most 80 columns, tested) and `CHANGELOG.md`.
  Each outcome prints one stderr line (`output-audit: fingerprint F: baseline written | recorded run N | rebaselined`); stdout stays as without the flag, except the `--json` `fingerprint` key `{path, status, fingerprint}`, present only with `--fingerprint`.
  A refusal goes to stderr only, stdout empty, in three parts: `recipe differs from F: runs under different recipes are not comparable`; each changed key on its own line (`filters.x: a -> b`); the full rerun command with the person's own `--since`, `--until`, `--transcripts`, `--json` and `--rebaseline` appended.
- Phase 3 — `docs/programmes/follow-ups/t87-output-audit-fingerprint.md`: save the second baseline week (the last complete Monday-to-Monday week) as JSON beside its sidecar under `$XDG_STATE_HOME/greenbelay/output-audit/` (default `~/.local/state/greenbelay/output-audit/`), and record its rows and fingerprint in the Resolution.

## Verification

- Unit tests: a golden fingerprint computed by the helper on one fixed recipe (with a non-ASCII value); the same recipe appends a run; two different weeks give the same fingerprint; a changed recipe refuses and leaves the sidecar bytes unchanged; `--rebaseline` keeps both recipes; each corrupt-sidecar case exits 1; a read-only directory exits 1 with the audit printed; a changed probe class moves the digest.
- Integration: the binary on a temp transcript root: first run writes the baseline, second records, an edited recipe gives exit 3 with empty stdout, and the pasted rerun command exits 0.
- Phase 3: re-running `output-audit --fingerprint` on the saved week's sidecar exits 0 and appends a run.
- `cargo test --workspace`.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: a CLI flag, no TUI; architect left out: no new contract)


## Full reviews (reference)

Round 2 findings were medium or low and carried into implementation, all built as asked: unique temp name removed on error and parent fsync; 0600 mode test; single-quoted rerun command (space and apostrophe test); BrokenPipe quiet with the recipe check before stdout; write-failure `status` `write-failed` and stderr text; corrupt-sidecar message with the `rm F && rerun` command and the cost; refusal says `--rebaseline` keeps both; changed keys in sorted order, `script` shown short; probes at each threshold's N-1, N and N+1 and the digest function taking the probe table; Phase 3 checks row count, fingerprint and the week in `runs[0].coverage`; Phases 1 and 2 ship as one PR; no `cargo test --workspace` row (the push gate runs it). No flock: MSRV 1.85 has no std file lock; last writer wins, documented.


## Outcome

Observed: `cargo test -p greenbelay-guard output_fingerprint` ok (golden hash from the Python helper, baseline-run-refusal-rebaseline flow with bytes unchanged on refusal, damaged sidecars, probes cover every kind and shape, digest moves with a probe, quoting, refusal text, dates); `cargo test --test output_audit_fingerprint` ok (baseline, run, refusal with empty stdout, `--rebaseline`, quoted rerun command, exit 2 and 1 cases, `--json` key, closed reader, unwritable directory). The binary on the real transcripts wrote the week 2026-12-14..21 as baseline; a re-run appended a run and exited 0 (that run was then removed from the saved sidecar); the Python helper's `fingerprint()` verified the sidecar. Delta review changes: `OnChange` enum, BrokenPipe-only stdout, same-line reasons, `Damaged` apart from `Unreadable` (rm advice only for damage), the re-read in `write`, symlinked sidecars written through, `--fingerprint` given twice is exit 2 (kept: a recorder never picks a file silently). Deliberate: library I/O (the guard crate does file I/O elsewhere) and `Plan::write` returning a message string. Deviation: the thresholds sit in `filters` rather than as probes at N-1, N and N+1 (probes are commands, not result sizes), so a threshold change moves the fingerprint.


## Implementation review

- implementation-review (opus): round 1 approve-with-changes, 4 blocking fixed; delta approve-with-changes (names, check restored); confirming delta approve-with-changes, only low findings. deliberate: the failed-write test's no-temp-file claim is partly vacuous (the temp file is never created when the blocker is a directory); the cleanup path is covered by reading, not a test.
- code-review backend (sonnet): approve-with-changes, 6 fixed or deliberate; confirming delta approve.
- code-review lang:rust (sonnet): approve-with-changes (non-ASCII panic fixed, `OnChange` enum, renames); confirming delta approve-with-changes, low only. deliberate: typed write errors and library I/O (guard crate does file I/O elsewhere); `Plan::write` returns a display string.
- code-review unix (sonnet): approve-with-changes (BrokenPipe-only stdout, remedy for damage only); confirming delta approve. deliberate: a stray `.tmp` after SIGINT is safe to delete; a dangling symlink sidecar is replaced.

<!-- panel: repos=greenbelay reviewers=backend,lang:python,lang:rust,tui,unix body-sha=0450f98d783e -->
