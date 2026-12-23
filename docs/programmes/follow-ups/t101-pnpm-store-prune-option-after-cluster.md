+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Read `pnpm store prune` after an option word that follows a `-c` cluster

## Question

From t90 (PR #606). `pnpm-store-prune` now reads the script after the values of options inside a `-c` cluster (`bash -cO extglob 'pnpm store prune'` fires). A separate option word after the cluster is still a miss: `bash -c -O extglob 'pnpm store prune'` stays silent, because the rule takes the word after `-c` as the script and that word is an option. The `holds-until:` comment on `is_c_option` still names this case.

decided-by: agent (ADR-0080): read the script past an option word that follows a `-c` cluster, the same way as a valued option inside the cluster, and drop the `holds-until:` comment for it. A `-c` string is the script whatever options come before it.

## Look at

- `crates/greenbelay-guard/src/rules/pnpm_store_prune.rs`: `is_c_option` and the `holds-until:` comment above it (around line 197), and `valued_letters` (the cluster's value-taking letters).
- `crates/greenbelay-guard/tests/corpus/pnpm-store-prune.cases`: add a `match` case for `bash -c -O extglob 'pnpm store prune'` and a `nomatch` echo control.

## Answer looks like

`bash -c -O extglob 'pnpm store prune'` fires, with its corpus case as `match` and an `echo` control as `nomatch`. The `holds-until:` comment for this case is removed. `cargo test -p greenbelay --test corpus` and `cargo test -p greenbelay-guard` pass, and `cargo test --workspace` passes.

## Resolution

decided-by: agent (ADR-0080): `pnpm-store-prune` reads past the option words after a `-c` cluster.
gist: `bash -c -O extglob 'pnpm store prune'` fires; the rule reads the first operand after `-c`, as each shell does.

`script_word` in `pnpm_store_prune.rs` skips option words and their values, ends at `--` or `-`, and keeps the shells apart where they differ: fish takes the next word, zsh and ksh attach a value to `o` and end options at a bare `+`, bash and dash run nothing after a long option. The `holds-until:` comment is gone. Corpus cases cover each form; `cargo test -p greenbelay --test corpus`, `cargo test -p greenbelay-guard` and `cargo test --workspace` pass.
