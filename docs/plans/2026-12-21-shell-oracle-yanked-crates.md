---
status: approved
branch: prog/follow-ups/f320-greenbelay-shell-oracle-yanked-crates
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/f320-greenbelay-shell-oracle-yanked-crates
---
# shell-oracle moves off four yanked crates

## Goal
`cargo audit` in `tools/shell-oracle` warns on four yanked crates
(pin-project-lite 0.2.17, serde, serde_core, serde_derive 1.0.229).
decided-by: agent (ADR-0080): move the lockfile to the non-yanked
releases, since newer compatible ones exist; no allow-list entry is needed.

## Non-goals
- No change to Cargo.toml requirements or shell-oracle source.

## Steps
1. `cargo update -p serde -p serde_core -p serde_derive -p pin-project-lite`
   in `tools/shell-oracle` (to 1.0.230 / 0.2.19).

## Verification
`cargo audit` in `tools/shell-oracle` prints no warning; `cargo test --locked` passes.
