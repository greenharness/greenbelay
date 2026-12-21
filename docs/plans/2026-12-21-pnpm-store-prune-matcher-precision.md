---
status: done
branch: prog/follow-ups/t81-pnpm-store-prune-matcher-precision
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t81-pnpm-store-prune-matcher-precision
---
# Matcher precision for `pnpm-store-prune`

## Goal

The rule `pnpm-store-prune` (t79) misses `corepack pnpm@9 store prune`,
`pnpm store --store-dir X prune` and wrapped forms (`env`, `sudo`, `bash -c`),
and misfires on a `-C`/`--dir` value named `run` or `exec` and on `pnpm add
store prune`. Make each listed form give the right verdict.

## Phases

- Phase 1 — `crates/greenbelay-guard/src/rules/pnpm_store_prune.rs`: read pnpm
  as pnpm does: skip global options (valued ones take their next word), the
  first word is the command, then `store` is its first argument and `prune`
  its second after skipping options (so `pnpm add store prune` is `add`).
  `corepack` accepts `pnpm` or `pnpm@<v>`. `env`/`sudo` are peeled by
  `Simple::program()`. every shell in `shell::SHELLS` with `-c '<string>'` is read as nested
  clauses (depth 3) through a new `shell::lex_unhidden`, because `lex` marks
  such clauses opaque; the rule moves from `Examine::Legacy` to
  `Examine::Analysis` to see the source. Corpus cases for each form.

## Verification

- Fires: `corepack pnpm@9 store prune`, `pnpm store --store-dir X prune`,
  `pnpm -C run store prune`, `pnpm --dir exec store prune`, `env|sudo pnpm
  store prune`, `bash -c 'pnpm store prune'`.
- Silent: `pnpm add store prune`, `bash -c 'echo pnpm store prune'`, and every
  earlier silent case.
- Observed: `cargo test -p greenbelay-guard --lib` and `-p greenbelay --test rules_json` pass, corpus included; a full `--workspace` run passed every target seen before the 20-minute cap cut `push_browser_check`.

## Implementation review

- implementation-review r1: approve-with-changes; fixed bool flag arg (`finish` fn), `holds-until:` on VALUED, shared `SHELLS`; `bash -lc` and `pnpm store prune | sh -c` now firing are deliberate: out of scope / correct.

- implementation-review delta: approve-with-changes; four findings resolved; one wording fix (SHELLS list) applied.

## Non-goals

Other wrappers (`xargs`, `ssh`); other pnpm subcommands.

## Code review

Declared code review for greenbelay: none — a one-rule matcher change covered by corpus cases.
