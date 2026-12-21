---
status: approved
branch: prog/follow-ups/t85-pnpm-store-prune-shell-option-cluster
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t85-pnpm-store-prune-shell-option-cluster
plan-id: p-01MABT3T85PNPMSHELLCLUSTER
---
# pnpm-store-prune reads `bash -lc '…'`

## Review panel
none — a one-predicate change in one rule, with corpus cases.

## Goal
`bash -lc 'pnpm store prune'` and `zsh -ic 'pnpm store prune'` fire; a cluster
without `c` (`bash -l script.sh`) reads no string.

## Non-goals
- No change to other rules or to `SHELLS`.

## Code review
- greenbelay: none — one small predicate, covered by corpus cases

## Phases
- Phase 1 — `crates/greenbelay-guard/src/rules/pnpm_store_prune.rs`: find the
  string after the first unquoted `-c` or short-option cluster (`-[A-Za-z]+`)
  containing `c`. Add corpus cases.

## Verification
`cargo test --workspace` passes (exit 0). Corpus replay: `bash -lc 'pnpm store prune'` match, `zsh -ic 'pnpm store prune'` match, `bash -l 'pnpm store prune'` nomatch (a cluster without `c`); the corpus test is rerun after the case edit. Rollback: revert the commit.
