+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Read `pnpm store prune` after an option word that follows `-c` in `pnpm-store-prune`

## Question

From t90 (PR #606). The rule now reads the script after the values of options in a `-c` cluster, so `bash -cO extglob 'pnpm store prune'` fires. A `-c` followed by a separate option word still misses: `bash -c -O extglob 'pnpm store prune'` reads the option word as the string, so a manual `pnpm store prune` in that string stays silent. The `holds-until:` comment on `is_c_option` (`pnpm_store_prune.rs`, lines 197-198) pins this as the known miss and names `bash -c -l '…'` too.

## Look at

- `crates/greenbelay-guard/src/rules/pnpm_store_prune.rs`: `is_c_option`, the cluster search after `-c`, and the `holds-until:` comment above `is_c_option`.
- `crates/greenbelay-guard/tests/corpus/pnpm-store-prune.cases`: add `match` or `nomatch` cases for `bash -c -O extglob 'pnpm store prune'` and `bash -c -l 'pnpm store prune'`, with the bash shell semantics checked against `bash -c` itself.

## Answer looks like

The string after `-c` is read when option words sit between `-c` and it, so `bash -c -O extglob 'pnpm store prune'` and `bash -c -l 'pnpm store prune'` fire, each with a corpus `match` case. The `holds-until:` comment above `is_c_option` is removed, or it names only what is still missed. `cargo test -p greenbelay --test corpus` and `cargo test -p greenbelay-guard` pass, and `cargo test --workspace` passes in CI.
