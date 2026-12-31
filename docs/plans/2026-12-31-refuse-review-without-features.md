---
status: done
branch: prog/feature-map/navy-ant-refuse-a-features-review-sent-without-the-block
repos: [greenbelay]
adrs: [ADR-0093, ADR-0099]
ticket: decisions:feature-map/navy-ant-refuse-a-features-review-sent-without-the-block
plan-id: p-01MB4RMGJMGYD12FMBW8XK3G86
---
# Refuse a review without features

## Review panel

👉 **Decide:** none — approve if a delta resumed with `SendMessage` should carry the block too.
📍 greenbelay · 7 phases · 2 releases · 4 merge candidates · next: implement Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-6).
**Changed by review:** refusal names files read and missing; broken resume judgement journalled; replay counts both directions.
**Verdicts:** 3 approve-with-changes, 1 approve; 3 carried; words 1126 → 1317 (×1.17); codex approve-with-changes, 1 carried.
📄 Full reviews: [reviews](2026-12-31-refuse-review-without-features.reviews.md)

## Picture

```
Agent launch / SendMessage resume of `implementation-review`
        |
        v
TREE block's repository has features/ ? --no--> silent
        | yes
        v
`# Features for the changed paths` in the message,
or in a file the message names ? --yes--> silent
        | no
        v
deny: "write the brief with `greenbelay review-brief`"
```

The hook refuses a review message before it is sent, unless it carries the block or names a file that does.

## Goal

Every implementation review of a repository with a feature map reads the features block, docs-only closures and delta rounds included. Of 530 relais reviews from 2026-12-23 to 12-30, 103 did not (feature-map t26): 97 had a hand-written message, 6 a session-written delta message. In the same change, `unmapped:` stops listing `features/` files and build or repository config (13 of t26's 30 findings).

Cause: a session writes the reviewer's message by hand (103 of 530 reviews, 19%). Target: 0 in teal-plains's recount.

## Non-goals

- Code-review profiles (`code-review-*`, `interface-review`) owe no drift lines, so their launches are not judged.
- The push check (`check_drift`) does not change.
- Whether a named brief belongs to the tree in the message is not judged: the push check binds the tree, this rule only asks for the block. A hand-typed heading passes too.
- Test layouts other than Rust's in `unmapped` (t23 left them to the fleet rollout).
- No change to ADR-0093 or ADR-0099: `unmapped` already means product code.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: one refusal text, no layout)

## Behaviour

New rule `review-without-features`, default and ceiling `deny`, judged in the hook on two events. The usual `greenbelay.review-without-features.stance` lowers it.

| Event | Judged when |
|---|---|
| `Agent` or `Task` launch | `subagent_type` is `implementation-review` |
| `SendMessage` | `to` is an agent id whose `subagents/agent-<id>.meta.json`, beside the session's transcript, says `agentType: implementation-review`, and the message has a TREE block (without one it is not a review round) |

Which repository: each `<<<TREE repo=…>>>` block in the message. A name is looked up as the working directory's repository when the names match (`relais` and `greenlift` are one), else by the plan root (`plan_root::locate`). A launch with no TREE block is judged on the working directory's repository. A repository keeps a map when `features_block::applies` says so, the same test `review-brief` uses, so the refusal never asks for a block `review-brief` would not write from the same checkout. A name that resolves to no directory is journalled `silent` with `repo_not_found` and allowed; a `SendMessage` with a TREE block whose `to` looks like an agent id but has no readable `agentType` is journalled `silent` with `agent_unknown` and allowed.

The block is present when a line of the message is `# Features for the changed paths`, or a line of a file the message names is. Files: absolute paths, `~/` paths and paths relative to the working directory, with surrounding quotes, backticks, brackets (`<` and `>` included), a leading `@` and end punctuation dropped, and a `key=value` word read as its value too. Only regular files, the first 1 MiB of each, at most 32, absolute and `~/` paths first. A path with a space is not found.

The refusal, one paragraph:

> this implementation review of relais carries no features block: neither the message nor a file it names has the line `# Features for the changed paths` (read without it: `/tmp/a.md`; not found: `/tmp/b.md`). Run `greenbelay review-brief -C <worktree under review> > <file>`, then send the review again with the file's absolute path in the message. If the command fails, fix what its stderr names; if its brief has no such line, the branch predates `features/`: rebase it first.

The two lists name at most 3 files each and are left out when empty. On a `SendMessage` the command carries `--interdiff <reviewed head>`, and the text adds that the full brief (no `--interdiff`) serves when that is refused.

When `agent-preferred-model` also fires on a launch: a refusal by either wins, and two refusals are joined so one relaunch fixes both. The features rule is judged first: a model correction it refuses is journalled `fix-dropped`, never `fixed`. Below `deny`, the correction still runs and the texts are joined.

`review-brief --interdiff` always writes the block in a repository with `features/`. Today a git error while listing the changed paths leaves it out with a notice, and the new rule would then refuse the brief greenbelay itself wrote. It becomes the degraded block (`drift | unverifiable | …`) with the notice `features block unverifiable: <git error>`. One function takes the listing's result and writes the block; the delta brief calls it.

`unmapped:` leaves out, and the closing line counts as `excluded`:

- `features/`, `.github/`, `.forgejo/`, `.gitea/`, `.circleci/`, `.cargo/` and `.claude/` at the root;
- by file name, in any directory: `Makefile`, `.gitlab-ci.yml`, `greengate.conf`, `greengate.pack`, `AGENTS.md`, `CLAUDE.md`, `relais.toml`, `greenlift.toml`, `greenspotter.toml`, `greenharness.toml`, `.adr.yaml`, `.gitignore`, `.gitattributes`, `rust-toolchain.toml`, and the manifests and lockfiles `Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `pnpm-lock.yaml`, `pnpm-workspace.yaml`, `yarn.lock`, `go.mod`, `go.sum`, `pyproject.toml`, `uv.lock`.

In the brief a path a feature owns is matched before this filter, so an owned config file still shows under its feature. `features-unsynced` filters before it asks greencrag, so it stops counting a branch that changes only such files; no relais feature owns one today.

## Phases

### Phase 1: the rule, the block and the filter, one pull request

- [x] `crates/greenbelay-process/src/features_block.rs`: the filter; a degraded block for changed paths git could not list; the heading as one public constant.
- [x] `crates/greenbelay-process/src/review_brief.rs`: the delta brief writes that degraded block.
- [x] `crates/greenbelay-guard/src/rules/review_without_features.rs`: the `RULE` (as `plan_review_panel` has its own in the guard); `crates/greenbelay-process/src/features_launch.rs`: the judgement.
- [x] `crates/greenbelay-guard/src/payload.rs`: a `SendMessage` event with the session's `transcript`; `crates/greenbelay-guard/src/settings.rs`: the `SendMessage` install target.
- [x] `src/hook.rs`, `src/rule_table.rs`, `crates/greenbelay-guard/src/rollup.rs`, `crates/greenbelay-guard/src/backtest.rs`, `crates/greenbelay-guard/src/corpus.rs`: dispatch and registration.
- [x] `docs/rules.md`, `docs/stances.md`, `CHANGELOG.md`.

### Phase 2: release and install

- [x] `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`: release the next minor with `tag-release`; upgrade greenbelay on this machine, run `greenbelay install --write` (adds the `SendMessage` block), then close the ticket in decisions with the observed refusal.

## Verification

| Check | Expected | Observed |
|---|---|---|
| launch on a mapped repository, hand-written message (hook test) | deny, names `greenbelay review-brief` | as expected (hook test) |
| same, block inline; block in a named file (bare, backticked, `key=/path`, `@/path`); repository with no `features/`; another agent type | silent | silent, each form |
| message names a brief without the block, or a file that does not exist | deny | deny, both files listed |
| session in another repository, TREE names the mapped one | deny | deny |
| `SendMessage` resume with a TREE block and no features block; then with one; then to another agent type | deny; silent; silent | deny; silent; silent |
| launch that also lacks its preferred model | one deny with both texts, no `fixed` line | one deny, both texts, `fix-dropped` |
| the same with the new rule at `advise` | model set, both texts | model set, both texts; at `observe` only the model note |
| `review-brief --interdiff` on a mapped repository: on top, rebased, with greencrag absent, for a profile | the heading each time | heading each time |
| the delta brief's block function given a git error (unit) | degraded block and notice | degraded block and notice; also through the binary, with a `git` that fails to list |
| `features/x.md`, `Makefile`, `.github/workflows/ci.yaml`, `crates/a/Cargo.toml`, `src/a.rs` unmatched | only `src/a.rs` is `unmapped:`, `excluded 4` | `unmapped 1; excluded 4` |
| near misses `src/features/a.rs`, `src/Makefile.rs`, `src/cargo/x.rs` | `unmapped:` | not excluded |
| `features-unsynced`, a branch changing only `Makefile` and `Cargo.toml` | `unowned` | `unowned`, with a stub that owns both |
| replay over the relais reviews of the last 9 days, inline and still-existing briefs | no refusal of one that had the block; those without it refused; both counts recorded | 0 of 208 with the block refused; 463 of 463 others on relais refused (206 name a brief since deleted), 20 more with a malformed TREE line, all relais; 0 of 1,100 on other repositories refused |
| installed binary, a real relais tree | refusal seen, then a `review-brief` launch passes; a real `SendMessage` resume of that reviewer without the block is refused, with it delivered | built binary on relais `origin/main`: refused, then full and delta briefs pass; installed 6.40.0, live hook: launch refused, then passed with the brief; `SendMessage` resume refused, then delivered with it |

## Decision log

- 2026-12-31: a message with no TREE block takes the repository from a named brief's TREE line before the working directory. The replay showed that a review of another repository, sent from a relais session, could otherwise never pass.
- 2026-12-31: the refusal also says to add `--plan <plan file>` when the branch does not change its plan (panel, backend round 2), that the path holds no space, and lists files that could not be read.
- 2026-12-31: a reviewer is resumed by agent id only: none of 2,128 recorded launches carried a name, so a `to` that is a name is not judged.
- 2026-12-31: the first relais run was cancelled at its wall time with its candidate kept (its worker had finished); the successor run-663e47b43bba6-eef1 was accepted.

## Outcome

Released in v6.40.0 and installed on this machine on 2026-12-31. On a real relais tree the live hook refused a launch and a resume without the block and let both through once they named the brief; the full and the delta brief carried the block, and `unmapped` left out the two `features/` files that tree changed. It changed no configuration file, so that half rests on the tests.

## Implementation review

- implementation-review (opus): round 1 approve-with-changes, 6 fixed; Delta, 1 blocker and 1 low fixed; confirming Delta approve. 276k tokens, 171 s.
- backend (sonnet): round 1, 4 low fixed; Delta, 1 low fixed; confirming Delta approve. 111k tokens, 111 s.
- lang:rust (sonnet): round 1, 3 low fixed; Delta approve. 124k tokens, 75 s.
- unix (sonnet): round 1, 2 low fixed; Delta approve. 93k tokens, 67 s.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,tui,unix body-sha=14e88d2af0ce -->
