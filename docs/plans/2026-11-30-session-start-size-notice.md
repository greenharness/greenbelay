---
status: done
branch: feat/session-start-size-notice
repos: [greenbelay]
adrs: []
---
# Session-start size notice

## Goal
At session start, greenbelay shows the repository's size summary from
`greenspotter size summary`, so a file growing past its mark is visible
without a command. A repository with no `[size]` config sees nothing new.
Ticket: decisions `code-size-signals` t10.

## Non-goals
- No new rule. The notice is advice from the summary command only.
- No change to greenspotter; it already prints at most four lines and
  nothing without a `[size]` config (verified at 0.22.0).
- No `layers summary` notice. Greenbelay never had one; the ticket's
  "same shape" refers to greenspotter's output, not greenbelay code.

## Code review
- greenbelay: backend, lang:rust, unix (tui left out: no terminal UI in this change)

## Behaviour
At every session start that `on_session_start` handles:

- The repository has a `[size]` section in `greenspotter.toml` at its
  root: greenbelay runs `greenspotter size summary -C <cwd> --no-color`
  under a deadline of 1 s, and adds at most four of its lines to the
  session-start context, each cut at 200 characters with a trailing `…`.
- No `[size]` section: no process is started, nothing is printed.
- Binary missing, too old, non-zero exit, timeout, spawn failure, or empty
  output: nothing is printed; one journal line records the outcome
  (`greenspotter-unavailable` or `greenspotter-slow`) once per session.
- The notice is placed after `plans::notice` and before `inbox_notice`.

## Phases
- [x] Phase 1 — size notice in the session-start context: `src/hook.rs`
  (`on_session_start`, a `size_notice` helper, its deadline constant and
  journal outcomes); one commit
- [x] Phase 2 — tests for each case: `tests/hook.rs`; one commit
- [x] Phase 3 — docs and changelog: `CHANGELOG.md`,
  `docs/session-notice.md` (a section per notice; there is no
  `docs/SPEC.md`); one commit

## Verification
Checked after Phase 2, in the worktree:
- `cargo test --locked --test hook -- size greenspotter` on the review-fix
  tree (bfbd31de): observed 11 passed, 0 failed (the 8 size-notice tests and
  3 guidance tests matching the filters); `cargo test --bin greenbelay
  size_summary_tests`: observed 5 passed, 0 failed.
- `cargo test` for the workspace: observed passing at every commit's
  pre-commit gate (cargo-test among 28 checks passed on bfbd31de); before
  the review fixes, 54 test binaries, 0 failed (a2b33460).
- A real session start in a repository with a `[size]` section prints at
  most four size lines, and in one without prints none (`greenbelay hook`
  fed a SessionStart payload, run from each directory).
  Observed 2026-11-30 with greenspotter 0.22.0: a scratch repository with
  `[size]` `ceiling = 10` and one 40-line file printed 2 size lines
  (`size (greenspotter.toml, ADR-0089):`, `files 1 over 10 …`); a scratch
  repository with no `greenspotter.toml` printed 0.

## Decision log
- 2026-11-30: plan written after the path was chosen (cap enforced in
  greenbelay; Opus review of that choice in the session). The plan-review
  panel did not run on this plan, recorded here.
- 2026-11-30: Phase 1 written by relais (run-661729cbf9311-173d0, candidate
  2177611b); both relais verifications blocked on disk_low (8.3 GiB free,
  8.0 GiB floor). Salvaged by hand: fmt, clippy -D warnings and
  `cargo test --workspace --locked` (54 binaries, 0 failed) pass on it.
- 2026-11-30: Phase 2 written by relais (run-66178b64f114c-11a5f, accepted).
  Corrected by hand: the slow-stub test slept 3 s against a 2.5 s bound,
  inside the 2.5 s budget a loaded host already broke once; now 10 s against
  8 s. All six new tests pass; the slow one ends in about 1.3 s.
- 2026-11-30: CI on PR #362 failed `tests (windows-latest)`: the size tests'
  stub uses `std::os::unix::fs::PermissionsExt`, which does not compile
  there. The size helpers and tests now sit in a `#[cfg(unix)] mod
  size_notice`, as the file's other unix-only tests are gated; the stub is a
  `/bin/sh` script, so the cases cannot run on Windows. Observed: the 8
  `size_notice::` tests pass, clippy `--all-targets -D warnings` clean.

## Implementation review
- implementation-review (opus): approve-with-changes, round 1 → Delta approve-with-changes; flag-argument helper, empty-output journal, journal-reading tests fixed; Verification rows rewritten with observed counts here. 52k+39k tokens, 55+40 s.
- backend (sonnet): approve-with-changes → approve; empty-output journal, journal assertions, commented header, "about a second" docs fixed. 51k+29k tokens, 21+8 s.
- lang:rust (sonnet): approve-with-changes → approve; pure `summary_lines`, `exit N`/signal excerpt, exhaustive `told` match fixed; deliberate: tabs dropped as control characters, greenspotter aligns with spaces. 46k+28k tokens, 16+9 s.
- unix (sonnet): approve-with-changes → approve; control characters dropped, commented header fixed; deliberate: ESC removed leaves `[0m` text, no control byte reaches the context. 47k+29k tokens, 18+8 s.
- Windows CI fix (cf7ab64d, `#[cfg(unix)] mod size_notice`): rebase and fix Deltas, all four seats approve; deliberate: the size tests stay unix only (the stub is a `/bin/sh` script), Windows keeps `size_notice` untested. 21-38k tokens each, 5-27 s.
