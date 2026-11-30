---
status: active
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
- [ ] Phase 2 — tests for each case: `tests/hook.rs`; one commit
- [ ] Phase 3 — docs and changelog: `CHANGELOG.md`, `docs/SPEC.md` (the
  session-start list, if it names the notices); one commit

## Verification
Checked after Phase 2, in the worktree:
- `cargo test -p greenbelay --test hook size` passes (every case above).
- `cargo test` passes for the workspace.
- A real session start in a repository with a `[size]` section prints at
  most four size lines, and in one without prints none (`greenbelay hook`
  fed a SessionStart payload, run from each directory).

## Decision log
- 2026-11-30: plan written after the path was chosen (cap enforced in
  greenbelay; Opus review of that choice in the session). The plan-review
  panel did not run on this plan, recorded here.
- 2026-11-30: Phase 1 written by relais (run-661729cbf9311-173d0, candidate
  2177611b); both relais verifications blocked on disk_low (8.3 GiB free,
  8.0 GiB floor). Salvaged by hand: fmt, clippy -D warnings and
  `cargo test --workspace --locked` (54 binaries, 0 failed) pass on it.
