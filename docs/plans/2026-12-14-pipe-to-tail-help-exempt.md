---
status: done
branch: prog/follow-ups/t51-pipe-to-tail-help-exempt
repos: [greenbelay]
ticket: greenbelay:follow-ups/t51-pipe-to-tail-help-exempt
plan-id: p-01M9TD9Y4YMXE52WHM4Z3N773A
---
# Exempt help forms from pipe-to-tail

## Review panel

👉 **Decide:** none — approve if exempting only the whole tokens `--help` and `-h`, with the value-flag miss accepted, is the fix.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, lang:rust, unix, tui (sonnet-5-5); codex: not installed.
**Changed by review:** a dedicated test with cluster, `--` and tag controls; the accepted `-m --help` miss written down; the Verification rows made input → expected.
**Verdicts:** round 1 three approve-with-changes, one approve; round 2 all approve or approve-with-changes (low only); 3 carried; words 173 → 323 (×1.87, tests and notes); remove 0, merge 0.

## Picture

```
is_mutating(cmd)
  not in MUTATING ........ false
  --dry-run .............. false
  --help | -h  (new) ..... false
  otherwise .............. true -> pipe-to-tail fires
```

The picture shows the order of exemptions; the row tagged "(new)" is the one this plan adds.

## Goal

`amont land --help 2>&1 | head -40` fires pipe-to-tail, though the help text of a mutating command is read, not run. `--dry-run` is already exempt; `--help` and `-h` join it.

## Phases

- [x] Phase 1 — exempt `--help` and `-h` from `is_mutating`, with a no-fire test per form, a quoted-`--help` control, a `-ah` cluster control and a `git commit -- --help` control, plus `git tag v1 --help` / `git tag v1 -h` and a gate `land -h` no-fire assert, all in a new test `help_forms_are_not_mutating`: `crates/greenbelay-guard/src/rules/pipe_to_tail.rs`

`--version` and `help <sub>` need nothing: `help` is no row of MUTATING, and `--version` on a mutating subcommand does not occur. The exemption is the whole unquoted token, before `--`. Known miss, accepted: `-h` or `--help` taken as the value of a preceding flag (`git commit -m --help`) is exempted, since `has_flag` does not know which flags take values. `-h` means help on every current MUTATING row (git, kubectl, helm, npm, gate `land`); a row added later where `-h` means something else must revisit this exemption.

## Verification

Run `cargo test -p greenbelay-guard`, and `cargo test -p greenbelay-guard help_forms_are_not_mutating` (a filter matching nothing is a failure). Input → expected:
- `amont land --help`, `greengate land --help`, `amont land -h`, `git push --help`, `git push -h`, `git tag v1 --help` → not mutating, no fire.
- `amont land`, `amont land "--help"`, `git commit -- --help`, `git commit -ah` → mutating, fires.
Actual: `help_forms_are_not_mutating` passed on the committed tree (47 s run); the full `cargo test -p greenbelay-guard` passed earlier on the first draft; reverting the exemption makes the test fail.

## Non-goals

No change to `-n`, `--dry-run`, or the rewrite path.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: no output change)

## Implementation review

- implementation-review (opus): round 1 approve-with-changes, delta approve-with-changes (low only); 4 round-1 findings fixed (tick, `holds-until`, tag row, this section).
- `harness.change-targets-a-counted-cause`: deliberate: no counted cause; the change fixes the guard's own false positive on read-only help text (the 2026-12 `amont land --help | head` firings, #503).
- Delta finding 3 (same-shape fire controls for the two pipeline asserts): deliberate: `amont land | tail -3` fires at the sibling test and the 374-firing backtest covers `head` sinks; a third pass is not allowed.
- code-review backend, lang:rust, unix: approve, approve, approve (low notes only: pipeline asserts added, the `-m --help` miss accepted).

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,unix,tui body-sha=d31af07b16fd -->
