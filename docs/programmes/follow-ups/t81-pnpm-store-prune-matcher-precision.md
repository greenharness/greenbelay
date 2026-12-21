+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Matcher precision for the `pnpm-store-prune` rule

## Question

Review findings left unfixed on t79 (PR #576). The rule `pnpm-store-prune` is correct on its tested cases, but its matcher misses or misfires on these forms:

- `corepack pnpm@9 store prune` stays silent, because the matcher wants exactly `pnpm`.
- A `-C` or `--dir` value named `run` or `exec` wrongly silences the rule.
- `pnpm store --store-dir X prune` is missed, because `store` and `prune` must be adjacent.
- `env`, `sudo` and `bash -c` wrappers are not looked through.
- `pnpm add store prune` can fire falsely.

## Look at

- `crates/greenbelay-guard/src/rules/pnpm_store_prune.rs`: the matcher on parsed operands.
- `crates/greenbelay-guard/tests/corpus/pnpm-store-prune.cases`: add a case for each form above.

## Answer looks like

Each listed form has a corpus case with its expected verdict, and the matcher gives that verdict: `corepack pnpm@9 store prune` and the `store --store-dir X prune` form fire; a `-C`/`--dir` value named `run` or `exec` does not silence; `pnpm add store prune` stays silent; the wrappers are looked through. `cargo test --workspace` passes.
