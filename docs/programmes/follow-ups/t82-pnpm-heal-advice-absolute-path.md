+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Give the `pnpm-store-prune` advice an absolute greenrack path

## Question

The advice for `pnpm-store-prune` says "from the greenrack checkout" and gives no absolute path to `scripts/pnpm-store-heal.mjs`. A user in another repository cannot run it from there. The remedy should resolve the greenrack path for any repository.

## Look at

- `crates/greenbelay-guard/src/rules/pnpm_store_prune.rs`: the advice text.
- greenrack `scripts/pnpm-store-heal.mjs`: the script the advice names, run with `--check` and then without it.

## Answer looks like

The advice names a path that resolves from any repository (for example by reading the greenrack checkout location the host already knows), and a test asserts the advice contains that resolved form rather than the bare phrase "the greenrack checkout". `cargo test --workspace` passes.
