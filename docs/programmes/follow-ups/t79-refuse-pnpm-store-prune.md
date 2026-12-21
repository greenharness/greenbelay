+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Refuse a manual `pnpm store prune`

## Question

`pnpm store prune` deletes store files with a hard-link count of 1, and esbuild's and msgpackr-extract's postinstall steps unlink the store copy of a file they replace. A prune then removes tarballs the lockfiles still pin, and `pnpm install --offline` fails on every repository that shares the store. greenrack f455 (greenrack#393) found one manual prune in fish history as the cause; greenrack f460 found the same four packages missing again on 2026-12-20 (esbuild 0.28.1 and 0.28.2, msgpackr-extract 3.0.3 and 3.0.4) and repaired them with greenrack's `scripts/pnpm-store-heal.mjs`. Nothing refuses the command before it runs. Moved here from greenrack f460, whose repos name only greenrack.

## Look at

- `crates/greenbelay-guard/src/rules/bare_stash_pop.rs`: an irreversible, rare command refused on its parsed program and subcommand.
- greenrack `scripts/pnpm-store-heal.mjs` (`--check` and repair): the advice can name it for a store already damaged.

## Answer looks like

A rule (for example `pnpm-store-prune`) fires on `pnpm store prune` wherever it sits in a compound command, with tests that it fires there and stays silent on `pnpm store add`, `pnpm store path`, `pnpm install` and `pnpm prune`. Its advice says why the prune breaks offline installs and names the heal script. It starts at `observe` like every new rule, with `max_stance` `deny` and `irreversible: true`; the graduation to `deny` follows the usual evidence path and is recorded in this ticket's Resolution.

## Resolution

gist: rule `pnpm-store-prune` (observe, max deny, irreversible) refuses a manual `pnpm store prune` on parsed operands.

Matches the adjacent operands `store`, `prune` (so `-C`/`--dir` forms, `cd x &&`, `corepack pnpm` fire); silent on `store add|path|status`, `install`, `prune`, `run|exec|dlx|create` before it, `--help`/`-h`, echoed or quoted text. Advice names the safe commands and greenrack's heal script (`--check`, then repair). Plan: `docs/plans/2026-12-21-refuse-pnpm-store-prune.md`. Graduation to `deny` follows the usual evidence path (`greenbelay graduate pnpm-store-prune`) once the rollup shows no false positives; recorded here when it happens.
