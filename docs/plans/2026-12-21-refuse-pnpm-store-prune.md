---
status: approved
branch: prog/follow-ups/t79-refuse-pnpm-store-prune
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t79-refuse-pnpm-store-prune
plan-id: p-01MAAWRAP224YAZWW8FMDX4VGK
---
# Refuse a manual `pnpm store prune`

## Review panel

👉 **Decide:** none — approve if one observe-stage rule on parsed operands is the whole fix.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** operands() match not subcommand(); runner and --help exclusions; advice text and tests specified.
**Verdicts:** r1 4 approve-with-changes; final 4 approve; 4 carried; words 165 → 339 (×2.05, fixes to wrong statements).

## Picture

```
command -> parse -> `pnpm store prune`?
                    yes: pnpm-store-prune, observe
                    no:  silent
```

The rule fires on the parsed program and its operands, never on raw text.

## Goal

`pnpm store prune` deletes store files with a hard-link count of 1; esbuild's
and msgpackr-extract's postinstall steps leave the store copy that way, so a
prune removes tarballs the lockfiles still pin and `pnpm install --offline`
fails for every repository sharing the store (greenrack f455, f460). Add a rule
`pnpm-store-prune` that fires on the parsed command, wherever it sits in a
compound command.

## Phases

- Phase 1 — `crates/greenbelay-guard/src/rules/pnpm_store_prune.rs`.
  Program `pnpm`, also behind `corepack`; silent when `--help` or `-h` is
  present; match the adjacent operands `store`, `prune` anywhere in
  `operands()` unless an earlier operand is `run`, `exec`, `dlx` or `create`
  (do not require `store` first: `--dir x` leaks `x`), not `subcommand()` (git-specific: None after `pnpm --dir x`);
  `continue`, never `?`. Registered in `rules/mod.rs`, `src/rule_table.rs`,
  the corpus (`tests/corpus/pnpm-store-prune.cases`, `corpus.rs`), `rollup.rs`
  RULE_TOOLS, `tests/rules_json.rs` irreversible list, `docs/rules.md`; grep
  `bare_stash_pop` after, for other sites (`graduate.rs`, `precision.rs`).
  Starts at `observe`, `max_stance` `deny`, `irreversible: true`, `Evidence`
  with trend Rare. Advice: a prune deletes store files with a link count of 1,
  which breaks `pnpm install --offline` for every repository sharing the
  store; remedy: for a damaged store run greenrack's
  `node scripts/pnpm-store-heal.mjs --check`, then without `--check` to
  repair; `pnpm store status` and `pnpm store path` are safe.

## Verification

- Fires: `pnpm store prune`, `cd x && pnpm store prune`, `pnpm -C x store
  prune`, `pnpm --dir x store prune`, `pnpm store prune --force`,
  `corepack pnpm store prune`.
- Silent: `pnpm store add|path|status`, `pnpm install`, `pnpm prune`,
  `echo pnpm store prune`, `pnpm run store prune`, `pnpm exec store prune`, `pnpm store add prune`,
  a quoted argument, `pnpm store prune --help`.
- A unit test asserts the advice names `pnpm store status` as the safe
  alternative and the heal script with `--check`.
- `cargo test --workspace` (corpus, rules_json) passes.

## Code review

- greenbelay: backend, lang:rust, unix

## Full reviews (reference)

Round 1 and 2: approve-with-changes (applied). Final bind: all approve. Carried into implementation: advice says to run the heal script from the greenrack checkout and the unit test asserts it; `pnpm --dir run store prune` is a known rare miss; adjacency misses `store --store-dir X prune`; no override line (the guard has none beyond the stance).

<!-- panel: repos=greenbelay -->
