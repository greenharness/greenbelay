---
status: done
branch: prog/follow-ups/t66-worktree-verbs-typed-errors-command-enum
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t66-worktree-verbs-typed-errors-command-enum
plan-id: p-01MA1WRJJYWDGTX6XAEZME7Y6F
---
# worktree verbs: typed errors and a command enum

## Observed results

- Before/after, `main` (`4524f074`) against the branch, fixture repo with an unreachable origin, stdin from `/dev/null`: `finish <path> --json` gives exit 3, identical stdout JSON (`reason` `fetch unavailable`, `detail` the git stderr) and identical stderr; `worktree bogus` exit 2 `the verb is start or finish`; `start x` and `start --nope` usage errors identical. Only the temp directory name differs.
- `cargo test -p greenbelay-process worktree` passes, including `git_error_text_is_the_old_string` (every variant, stderr ending in a newline) and `verbs_parse_by_word`; `cargo test --test worktree` (unchanged) passes, t63's interrupt test included.
- Not run: fetch-timeout, add-refused and unreadable-probe paths against a failing git; their text is pinned by the unit test and `tests/worktree.rs` pins their exit codes and `reason`.

## Implementation review

- implementation-review: round 1 rework (tests and renames lost to a blocked command, optional verb); delta approve-with-changes, verification wording fixed to what ran.
- backend: round 1 approve-with-changes; delta approve.
- lang:rust: round 1 approve-with-changes; delta approve. `Debug` on `Verb` and the `Verb::Start` placeholder in `Options`: deliberate: low, no behaviour.

## Review panel

👉 **Decide:** none — approve if identical output under typed errors is a good enough bar.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, rust, tui, unix (sonnet-5-5).
**Changed by review:** `Stderr`/`NotRun` replace fetch-named variants; before/after checks on every failure path; t63 non-goal.
**Verdicts:** r1 four approve-with-changes; r2 two approve, two approve-with-changes; delta four approve; 0 carried; words 242 → 347 (×1.43, verification fixes); remove 0, merge 0.

## Picture

```
args --parse--> Verb::Start | Verb::Finish
      --run--> start() / finish() --> Outcome
git, fetch --> Result<_, GitError>
      --Display--> same text in say()
                   and in JSON detail
```

The picture shows the two typed seams; every output stays as it is.

## Goal

`greenbelay worktree` names its subcommand with an enum (`Verb`) instead of a string compared at two places, and its git and fetch failures are a typed error (`GitError`) instead of a formatted `String`. Invariant: exit codes (0, 1, 2, 3), stdout, stderr text and the JSON `reason` and `detail` values are byte-identical to today.

## Non-goals

- No new verb, flag, exit code or message wording.
- No change to other verbs' modules.
- No change to the SIGINT cleanup of `start` (t63).

## Code review

- greenbelay: backend, lang:rust (no ui or ops profile: no surface change)

## Phases

- [x] Phase 1 — in `crates/greenbelay-process/src/worktree.rs`: `enum Verb { Start, Finish }` set by `parse` (the typed word is kept beside it only to name a bad verb) (an unknown verb stays the usage error `the verb is start or finish`), matched in `run`; `enum GitError { Failed { args (joined with a space), stderr (untrimmed) }, Unrunnable { args }, FetchTimeout(u64), Stderr(String) (a probe's own stderr or fixed reason, for fetch and for non-fetch probes alike), NotRun }`, with a `Display` that does not trim and yields the current strings, returned by `git_ok` and `fetch`; the call sites format with `{why}` and put `why.to_string()` in `detail`.

## Verification

- `cargo test` (`tests/worktree.rs` unchanged and green: exit codes and JSON are pinned there), `cargo clippy`, the repository gates.
- A unit test pins each `GitError` Display string (every variant) to the old text, with stderr ending in a newline.
- Before/after on `main` and the branch with a failing git: exit code, stdout, stderr and JSON `detail` of the fetch-failure, fetch-timeout, unknown-verb, `git worktree add` refused, unreadable-probe (failing `rev-parse`, `merge-base`) and `finish` remove-refused paths are identical; the t63 interrupt test stays green.

## Full reviews (reference)

- backend: approve-with-changes, then approve (verification not pinned beyond Display; fixed).
- rust: approve-with-changes, then approve (fetch-named variants used for non-fetch probes; renamed).
- tui: approve-with-changes, then approve (stderr/JSON detail call sites; added).
- unix: approve-with-changes, then approve (stream comparison, t63 non-goal; added).

<!-- panel: repos=greenbelay reviewers=backend,rust,tui,unix body-sha=3e985c000045 -->
