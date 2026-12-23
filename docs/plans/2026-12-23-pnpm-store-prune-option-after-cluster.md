---
status: done
branch: prog/follow-ups/t101-pnpm-store-prune-option-after-cluster
repos: [greenbelay]
ticket: greenbelay:follow-ups/t101-pnpm-store-prune-option-after-cluster
plan-id: p-01MAG9AHBXW7KJY67KYQ06SDQM
---
# Read past option words after a `-c` cluster

## Review panel

👉 **Decide:** none — approve if reading past option words after `-c` is the whole fix.
📍 greenbelay · next: Phase 1. Panel: architect, backend, lang:rust, po, tui, unix (sonnet-5-5), codex.
**Changed by review:** zsh/ksh attached `-o` values; fish skips the walk; more corpus boundaries.
**Verdicts:** 4 approve-with-changes, 3 approve in round 1 (codex included), backend approve after; 2 carried; words 316 → 420.

## Picture

```
bash -c -O extglob 'pnpm store prune'
     │  │  │        └─ first operand: the script (read)
     │  └──┴─ option and its value: skipped
     └─ cluster holding c
```

The rule skips the option words after the cluster and reads the first operand as the script.

## Goal

`pnpm-store-prune` fires on `bash -c -O extglob 'pnpm store prune'`: after the `-c` cluster the rule reads past further options, as the shell does, and reads the first operand as the script.

## Phases

### Phase 1: the fix

1. In `crates/greenbelay-guard/src/rules/pnpm_store_prune.rs`, a `script_word` function walks the words after the `-c` cluster. It first skips the cluster's value words. Then, for each word: `--` or `-` ends the options and the next word is the script; a longer word starting `-` or `+` is skipped, with its value words when it is a short cluster (`--long` words take none); any other word is the script. In zsh and ksh, `o` takes the next word only when it is the cluster's last letter (`-onomatch`, `-oerrexit` carry their value); one value-word helper applies this to the `-c` cluster and to later clusters. So in those shells a word is the `-c` cluster only when `c` comes before any `o`. `fish` skips the walk: its `-c` takes the next word as the command. The `holds-until:` comment above `valued_letters` goes.
2. In `crates/greenbelay-guard/tests/corpus/pnpm-store-prune.cases`: `match` for `bash -c -O extglob`, `bash -c -l`, `bash -c +O extglob`, `bash -c -o pipefail`, `bash -c --`, `bash -c -`, `bash -c -e`, `bash -c +e`, `zsh -c -onomatch`, `zsh -c -o errexit`, `zsh -c --errexit`, `zsh -onomatch -c` and `zsh -onocorrect -c` before `'pnpm store prune'`; `nomatch` echo controls for `bash -c -O extglob` and `bash -c --`, and `nomatch` for `bash -c -- -l`, `fish -c -l` and `zsh -onomatch` before `'pnpm store prune'`. Also `match` for `ksh -c -oerrexit 'pnpm store prune'` and `nomatch` for `ksh -c -oerrexit 'echo x' 'pnpm store prune'`. A `patch:` line goes under Unreleased in `CHANGELOG.md`.

## Verification

`cargo test -p greenbelay --test corpus`, `cargo test -p greenbelay-guard` and `cargo test --workspace` pass; the new corpus cases give the listed verdicts, and the `match` cases fail without the code change.

## Observed

| Input (guard verdict, scored by `cargo test -p greenbelay --test corpus`) | Expected | Actual |
|---|---|---|
| `bash -c -O extglob 'pnpm store prune'`, before the change | silent | `rule did not fire` (as were the other new `match` lines then listed, 15 in all; `bash -c + -e` and `zsh -c +` were added with the fix and not run against the old rule) |
| the same, after the change | fires | fires |
| `bash -c -O extglob 'echo pnpm store prune'` | silent | silent |
| `ksh -c + -e 'echo X'` in real ksh; `bash`/`dash -c --help 'echo X'` | nothing printed | ksh runs `-e` (127); bash and dash refuse the option (2) |

`cargo test -p greenbelay --test corpus`, `cargo test -p greenbelay-guard` and `cargo test --workspace` passed before the rename and rebase; the corpus test passed again after the rename.

## Non-goals

Long options that take a value (`--rcfile f`; bash refuses it after `-c`), and other options before `-c`, which already work.

## Implementation review

- implementation-review round 1: approve-with-changes; `c` renamed `cluster_at`, observed results recorded (90k, 32 s).
- Delta: approve-with-changes; one low, the before-run count, corrected above (46k, 34 s).

## Code review

- greenbelay: none — a small rule fix with corpus cases

## Full reviews (reference)

- backend (31k, 61 s; round 2 23k, 31 s; re-run 22k, 37 s): approve-with-changes → approve; corpus gaps.
- lang:rust (32k, 94 s): approve-with-changes; zsh `-o…` cluster, `--` pinned, fish.
- unix (23k, 38 s): approve; `zsh -onomatch -c` case.
- architect (33k, 67 s): approve-with-changes; shared value-word helper, fish.
- tui (18k, 20 s), po (22k, 22 s): approve, none.
- codex: approve-with-changes; ksh attached `-o` (high, applied). Carried into implementation: bare `+` ends options in zsh/ksh but not bash/dash; bash rejects long options after `-c`, so return no script there.

<!-- panel: repos=greenbelay reviewers=architect,backend,language,po,tui,unix body-sha=c4c6a91996cf -->
