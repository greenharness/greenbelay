---
status: approved
branch: prog/follow-ups/f320-greenbelay-shell-oracle-yanked-crates
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/f320-greenbelay-shell-oracle-yanked-crates
plan-id: p-01MABT2TPBK30CT8XNVXYJAPTK
---
# shell-oracle moves off four yanked crates

## Review panel
none — approve if a lockfile-only bump to non-yanked releases is the whole bet.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** Verification names its commands, rollback and per-crate versions.
**Verdicts:** round 2: 1 approve, 1 approve-with-changes; 4 carried; words 103 → 144 (×1.4, verification only).

## Goal
`cargo audit` in `tools/shell-oracle` warns on four yanked crates
(pin-project-lite 0.2.17, serde, serde_core, serde_derive 1.0.229).
decided-by: agent (ADR-0080): move the lockfile to the non-yanked
releases, since newer compatible ones exist; no allow-list entry is needed.

## Non-goals
- No change to Cargo.toml requirements or shell-oracle source.

## Code review
- greenbelay: none — the diff is `Cargo.lock` only (checked in Verification)

## Phases
- Phase 1 — `tools/shell-oracle/Cargo.lock`:
1. `cargo update -p serde -p serde_core -p serde_derive -p pin-project-lite`
   in `tools/shell-oracle` (serde, serde_core, serde_derive to 1.0.230; pin-project-lite to 0.2.19; any
   non-yanked version cargo selects is accepted).

## Verification
In `tools/shell-oracle`: `cargo audit -D warnings` exits 0 (it exits non-zero before
the bump); `cargo test --locked` passes; `git diff --name-only` lists only
`tools/shell-oracle/Cargo.lock`, and its changed packages are only the four crates.
Rollback: revert the commit.

## Full reviews (reference)
- backend: r1 approve-with-changes, r2 approve-with-changes; carried: record the pre-bump audit baseline, `name@version` fallback, transitive crates named (all observed: 4 yanked warnings before, 0 after, only the four crates' versions changed).
- lang:rust: r1 approve-with-changes, r2 approve. tui, unix: r1 approve-with-changes (low).

<!-- panel: repos=greenbelay -->
