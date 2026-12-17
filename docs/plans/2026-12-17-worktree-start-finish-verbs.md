---
status: active
branch: feat/worktree-verbs
repos: [greenbelay]
adrs: []
ticket: decisions:mechanical-verbs/t03-worktree-verbs
---
# `greenbelay worktree start|finish`

## Goal

- G2: worktree start and finish verbs replace hand worktree setup and teardown.
- Invariant: finish never removes a worktree with unmerged or unpushed work, and never uses `--force`.

Owner, flags and exit codes are decided by t02 (mechanical-verbs): `greenbelay worktree start <repo> <slug> --branch B [--base origin/main] [--no-bootstrap] [--json]` and `finish <path> [--abandon] [--json]`. Exit 0 done, 1 stopped on a judgement (JSON names it), 2 refused, 3 board or fetch unavailable.

## Picture

```
start: fetch -> board (own binary, --json) -> overlap? --yes--> print, exit 1
                                              no -> worktree add --no-track origin/base
                                                    -> bootstrap -> clean-tree check -> JSON
finish: board entry for path -> merged? clean? no live claim? --no--> print why, exit 1
                                  yes -> worktree remove (no --force) -> branch -d
```

## Phase 1

- [ ] New `worktree` module in greenbelay-process, `greenbelay worktree` in main.rs, usage text.
- [ ] start: overlap = another board entry with the same branch or the same `--ticket`; refuses and prints it as the open decision. Bootstrap: `relais.toml` setup argv, else a lockfile table (flagged `detected`), failure is a stop with facts.
- [ ] finish: removes only when the board reads the branch merged, the tree is clean, nothing untracked and no live owner; `--abandon` needs a clean tree only. Never `--force`.
- [ ] Tests (tests/worktree.rs): overlap on the board stops start, unmerged work kept, merged work removed.
- [ ] CHANGELOG entry, release.
