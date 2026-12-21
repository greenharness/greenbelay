+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Read `bash -lc` strings in `pnpm-store-prune`

## Question

t81 (PR #580) made `pnpm-store-prune` read `bash -c '…'` strings. It still
misses `-c` inside a short-option cluster such as `bash -lc '…'` or
`zsh -ic '…'`, so `bash -lc 'pnpm store prune'` stays silent.

## Look at

- `crates/greenbelay-guard/src/rules/pnpm_store_prune.rs`: how it finds the
  `-c` string of a shell in `SHELLS`.
- `crates/greenbelay-guard/tests/corpus/pnpm-store-prune.cases`.

## Answer looks like

`bash -lc 'pnpm store prune'` and `zsh -ic 'pnpm store prune'` fire, and each
has a corpus case. A cluster without `c` (`bash -l script.sh`) does not
read a string. `cargo test --workspace` passes.

## Resolution
gist: pnpm-store-prune reads the string after `-c` or a short-option cluster holding `c` (`bash -lc`, `zsh -ic`); a cluster without `c` reads none; four corpus cases.

`cargo test --workspace` passes.
