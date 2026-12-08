---
status: done
branch: prog/follow-ups/t27-ci-test-skip-signature
repos: [greenbelay]
adrs: [decisions:ADR-0087]
ticket: greenbelay:follow-ups/t27-ci-test-skip-signature
plan-id: p-01M9B0RH2CCX11DY2RZ0H1M7PT
---
# The CI test step runs the command its signature proves

## Review panel
👉 **Decide:** none: the programme's approval covers it.
📍 greenbelay · 2 phases · next: Phase 1. Panel: backend, platform (sonnet-5-5), codex (gpt-6-astra).
**Changed by review:** both unix legs named; the PR's CI logs must show the 5 tests; featureless-build trade stated.
**Verdicts:** backend approve; platform and codex approve-with-changes; 2 carried, codex high rejected; words 439 → 505 (×1.15).
📄 Full reviews: [reviews](2026-12-08-ci-test-step-matches-gate.reviews.md)

## Picture

```
 who earns the `pre-push-cargo-test` signature          CI step it skips
 ------------------------------------------------      -------------------
 before  push gate:    --workspace --all-features      --workspace --locked
         commit twin:  --workspace --locked

 after   push gate:    --workspace --all-features      --workspace
         commit twin:  --workspace --all-features        --all-features
                       --locked
```

Both ways to earn the signature, and the step it skips, enable every feature.

## Goal
A skipped CI test step and the signature that skips it cover the same tests.
Today `greengate tree-parity` warns that they do not, and they do not: 5
failure-injection tests (`tests/quiet.rs`, mod `injected`, behind the
`test-hooks` feature) run under `--all-features` only. CI never ran them, and
a signature earned by the commit twin never ran them either.

## Non-goals
- Changing greengate: its built-in push gate command and what `tree-parity`
  compares stay as they are.
- `make test`'s and `relais.toml`'s own `--features test-hooks --test quiet`
  steps, now redundant but harmless.
- The `shell-oracle` and `beacon-schema` jobs, which no signature skips.

## Code review
- greenbelay: backend, platform

## Behaviour
- `.github/workflows/ci.yaml`, job `test`: the attested step runs
  `cargo test --workspace --all-features`.
- `greengate.conf`: the `pre-commit cargo-test` declaration runs
  `cargo test --workspace --all-features --locked`. `pre-push-cargo-test`
  defers to its stamps, so both ways to earn the signature now enable every
  feature (decisions ADR-0087: the same declared command).
- `greengate tree-parity` prints no warning.
- The ubuntu and macOS legs, when not skipped, now run the 5 `injected` tests. The
  windows leg gains none (`tests/quiet.rs` is `#![cfg(unix)]`).
- `--locked` leaves the CI step, because `tree-parity` counts it as a
  different command. A stale `Cargo.lock` still fails CI: job `msrv` runs
  `cargo check --workspace --locked --all-targets` on every run, with no
  `if:`. The commit twin keeps `--locked`.
- The test step and both gates now run the `test-hooks` build only. The
  featureless bodies that ship (`clip`, `running_after`) are still compiled by
  jobs `rust` and `msrv`, and match the hooked ones with the variables unset.

## Phases
- [x] Phase 1: make both commands enable every feature, with the two
  comments that explain them: `.github/workflows/ci.yaml`, `greengate.conf`.
  The edited manifest is accepted with `greengate trust` in the worktree;
  trust is keyed on content and shared by the worktrees, so the live
  checkout needs no second grant after it fast-forwards.
- [x] Phase 2: close the ticket:
  `docs/programmes/follow-ups/t27-ci-test-skip-signature.md`.

## Decision log
- 2026-12-08: change the CI step and the commit twin rather than record the
  difference as harmless, because 5 tests differ.

## Verification
- `greengate tree-parity` in the worktree → no output. Observed: exit 0,
  nothing printed (before the change: the warning on `ci.yaml:261`).
- `cargo test --workspace -- --list`, with and without `--all-features` →
  observed before the change: 2674 and 2679 tests, the 5 extra all
  `injected::`, none lost.
- `greengate run --stamp cargo-test` on the committed tree → observed:
  stamped `pre-commit-cargo-test`, `pre-push-cargo-test` covered by it, the 5
  `injected::` tests each `ok`.
- `cargo check --target x86_64-pc-windows-gnu --workspace --all-features
  --tests` → observed: finished, exit 0.

## Implementation review
- implementation-review: approve-with-changes; 3 plan-record findings fixed here, CI check moved to the PR (44k, 31 s).
- backend: approve, no findings (62k, 42 s).
- platform: approve, no findings (61k, 78 s).

<!-- panel: repos=greenbelay reviewers=backend,platform body-sha=458fb37df153 -->
