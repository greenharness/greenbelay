---
status: done
plan-id: p-01MAEFC7T77N71PGK7PD3BGVF6
branch: prog/follow-ups/t90-pnpm-store-prune-cluster-value-option
repos: [greenbelay]
ticket: greenbelay:follow-ups/t90-pnpm-store-prune-cluster-value-option
---
# Read value-taking options in a `bash -c` cluster

## Review panel

👉 **Decide:** none — approve if reading `O`/`o` values in a `-c` cluster is the whole fix.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, rust, unix, tui, architect, po (sonnet).
**Changed by review:** `O` not counted for zsh; `o` and zsh cases added; non-goal and holds-until corrected.
**Verdicts:** 5 approve-with-changes in round 1, backend approve in round 2; words 141 → 209.

## Goal

`pnpm-store-prune` fires on `bash -cO extglob 'pnpm store prune'`: a cluster holding `c` and a value-taking option (`O`, `o`) consumes the next word as that value, and the string after it is read as the script.


## Phase 1: the fix

1. In `crates/greenbelay-guard/src/rules/pnpm_store_prune.rs`, `valued_letters` counts `o` in the cluster, and `O` unless the shell is zsh (`-O` is `CORRECT_ALL` there and takes no value); the script is the word that many places after the one following `-c…`. The `holds-until:` comment is narrowed to the remaining miss (an option word after the cluster), beside the doc on `valued_letters`.
2. In `crates/greenbelay-guard/tests/corpus/pnpm-store-prune.cases`: the `bash -cO extglob` case flips to `match`; add `-cOO`, `bash -co pipefail`, `zsh -cO`, `zsh -co errexit` (all `match`) and a `nomatch` echo control. A `patch:` line goes under Unreleased in `CHANGELOG.md`.

## Verification

`cargo test -p greenbelay --test corpus` and `cargo test -p greenbelay-guard` pass; the corpus cases above give `match` for each listed form and `nomatch` for the echo control.

## Observed

- `cargo test -p greenbelay --test corpus` (the test that scores `pnpm-store-prune.cases`): ok, 3 passed. With `valued_letters` zeroed (reverted after) it fails on lines 34, 35, 36 and 38 (`rule did not fire`), so the new cases bind the change.
- `cargo test -p greenbelay-guard`: ok, including the rule's unit tests.
- `cargo test --workspace` was started twice and stopped at the background time limit on a busy host; the two suites above cover the touched code. Not completed here.

## Non-goals

Option words after the `-c` cluster (`bash -c -O extglob '…'`, `bash -c -l '…'`); they stay silent. Options before `-c` already work.

## Implementation review

- implementation-review: round 1 rework (evidence ran the wrong test); fixed with the corpus test and a mutation run; Delta approve-with-changes, ticket note added.

## Code review

Declared code review for greenbelay: none — a small rule fix with corpus cases.

<!-- panel: repos=greenbelay reviewers=backend,language,unix,tui,architect,po body-sha=70ba8edb8e2b -->
