---
status: done
branch: prog/follow-ups/t23-map-git-test-tidy
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t23-map-git-test-tidy
plan-id: p-01M99XPPSY2GAG0SNEM0BYB5KB
---
# Map git test tidy

## Review panel

👉 **Decide:** none — approve if a spawn parameter may replace the ticket's stub `git`.
📍 greenbelay · 2 phases · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5), codex.
**Changed by review:** control asserts the env scrub; old past-deadline assertion deleted; Goal names the release.
**Verdicts:** round 2 two approve, two approve-with-changes (low); codex approve; 1 carried (rename old test); words 377 → 437 (×1.16).
📄 Full reviews: [2026-12-08-map-git-test-tidy.reviews.md](2026-12-08-map-git-test-tidy.reviews.md)

## Picture

```
 today                               after this plan
 -----                               ---------------
 map_git: [7 GIT_* names]            GIT_REPO_VARS (one const)
 temp_repo: [same 7 names]              |-> map_git
                                        `-> temp_repo
 past-deadline test:                 map_git -> map_git_with(spawn)
   None with or without                test passes its own spawn:
   the early return                    called past the deadline = fail
```

The list lives once, and removing the early return turns a test red.

## Goal

Two low findings from t22 (PR #407): the seven repository-aiming `GIT_*` names are listed once, and a test fails when `map_git` no longer returns before spawning once its deadline is past. Both ship in greenbelay 6.26.2, as the ticket asks.

## Non-goals

- Any change to what the preview gate decides, spawns or journals.
- The other `GIT_*` scrubs outside `programme.rs`.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: no output change)

## Behaviour

No observable change in a release build.

## Design

- A module-level `const GIT_REPO_VARS: [&str; 7]` in `programme.rs`, used by `map_git` and by the `temp_repo` test helper.
- `map_git` becomes a one-line call of `map_git_with(dir, args, deadline, std::process::Command::spawn)`; `map_git_with` holds today's body and takes `spawn: impl FnOnce(&mut Command) -> std::io::Result<Child>`.
- Test: with a past deadline, the `spawn` passed in is never called; with a live deadline it is called (the control). It records the call and returns `Err`, so it starts no process. In the control it also asserts that `Command::get_envs` shows every `GIT_REPO_VARS` name removed (value `None`) and `GIT_TERMINAL_PROMPT=0`. The past-deadline assertion in the existing `map_git` test is deleted (it cannot fail on a missing early return); its live `rev-parse HEAD` read stays.
- The ticket suggested a sleeping stub `git` on `PATH`. It cannot tell the two apart: without the early return, `recv_timeout(0)` still returns `None` at once and `Reaped` kills the stub. A marker file written by the stub races that kill, and changing `PATH` in a threaded test binary would leak into sibling tests. The ticket's acceptance (fails without the early return) is what the spawn parameter meets.

## Phases

- [x] Phase 1 — shared constant, spawn parameter, test and release note: `crates/greenbelay-process/src/programme.rs`, `CHANGELOG.md`
- [x] Phase 2 — greenbelay 6.26.2 patch release after the merge: `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `greenharness.toml`

## Verification

- Phase 1: `cargo test -p greenbelay-process programme` passes; with the early return removed, the new test fails; restored, it passes; with the `env_remove` loop removed, it fails; restored, it passes. `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` exit 0. `grep -c GIT_NAMESPACE crates/greenbelay-process/src/programme.rs` prints 1.
  Observed: 17 `programme` tests pass; without the early return the new test fails (`no spawn past the deadline`); without the loop it fails (`GIT_DIR`); restored, 17 pass. clippy and fmt exit 0; the grep prints 1; the commit gate passed (28 checks).
- Phase 2: the `tag-release` checks (the published release for v6.26.2 exists).
## Implementation review

- Round 1: implementation-review, lang:rust, unix approve; backend approve-with-changes (low: expected names came from the constant; fixed). 170k, 49 s.
- Delta: implementation-review and backend approve. 35k, 19 s.
- deliberate: lang:rust's optional nit, the remaining `std::process::` full paths, is left as it is.

Phase 2: prepared as 6.26.2 after #410 merged; the release evidence is on the tag.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,tui,unix body-sha=6b7e747d84e3 -->
