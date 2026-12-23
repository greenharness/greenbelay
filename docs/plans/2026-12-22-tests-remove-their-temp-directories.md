---
canonical: decisions:docs/plans/2026-12-22-tests-remove-their-temp-directories.md
phases: [2]
status: done
branch: prog/follow-ups/f565-tests-remove-their-temp-dirs
ticket: decisions:follow-ups/f565-tests-remove-their-temp-dirs
canonical-plan-id: p-01MAFXG5GPWAH4HYS9GW3S2745
---
# Tests remove their temp directories (pointer)

This repository's slice of the canonical plan in decisions: Phase 2.

## Code review
- greenbelay: unix (backend, lang:rust, tui left out: same script and same contract test as relais)

## Recorded

| Input | Expected | Observed |
|---|---|---|
| `cargo test --workspace --all-features` on `origin/main`, empty `TMPDIR` | entries left | 2,266 entries, 197 MB |
| the same on the branch | 0 entries, a runner directory seen during the run | 0 entries, directory seen |
| that run had 3 failing tests | red, 0 entries | exit 101, 0 entries |
| those 3 `injected::` tests alone | green | 30 of 30: another build of this session had replaced the binary they drive, without its `test-hooks` feature |
| the 4 `worktree` tests red in the `origin/main` run | green | green; the cause there was not looked into (3 test SIGINT, which that run may have started with ignored) |
| library tests alone, new names in `/tmp` and the per-user temp directory | none of this suite's | 1,700 passed, none |
| `cargo test` in `tools/beacon-schema` and `tools/shell-oracle` | 0 entries | 2 and 20 passed, 0 entries |

A killed binary, a killed runner and a deleted `runner` line were checked in
greenspotter, whose script and test are the same.

## Implementation review

- implementation-review (opus): approve, no finding. 108k tokens, 75 s.
- unix (sonnet): approve, no finding. 62k tokens, 36 s.
