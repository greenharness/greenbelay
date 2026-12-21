+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Read `bash -cO <value> '…'` strings in `pnpm-store-prune`

## Question

t85 (PR #591) made `pnpm-store-prune` read the string after `-c` or a short-option cluster that holds `c`. A value-taking option inside the cluster, such as `bash -cO extglob 'pnpm store prune'`, makes the next word read as the script (`extglob`), so the rule stays silent on a manual `pnpm store prune` in that string. t85 pinned this as a known miss: a `holds-until:` comment on `is_c_option` and a `nomatch` corpus case.

## Look at

- `crates/greenbelay-guard/src/rules/pnpm_store_prune.rs`: `is_c_option` (line 176) and the `holds-until:` comment above it (line 173), and the cluster search at line 149.
- `crates/greenbelay-guard/tests/corpus/pnpm-store-prune.cases`: the `nomatch` case for `bash -cO extglob 'pnpm store prune'`.

## Answer looks like

A cluster that holds `c` and a value-taking option (`O`, `o`) consumes the next word as that option's value, so the string after it is read as the script. `bash -cO extglob 'pnpm store prune'` fires, and its corpus case flips from `nomatch` to `match`. The `holds-until:` comment on `is_c_option` is replaced by a note on the value-taking rule. `cargo test --workspace` passes.
