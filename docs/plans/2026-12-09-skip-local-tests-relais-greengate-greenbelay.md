---
canonical: decisions:docs/plans/2026-12-09-skip-local-tests-relais-greengate-greenbelay.md
phases: [2]
status: active
---
Part of [Skip local tests in relais, greengate, greenbelay](https://github.com/fredericrous/decisions/blob/main/docs/plans/2026-12-09-skip-local-tests-relais-greengate-greenbelay.md).

## Code review

- greenbelay: none — config and markdown only

## Handoff

2026-12-09 mid-phase at 319k

- **Phase:** Phases 2–4 of the canonical plan (decisions main), step:
  waiting for the person's `greengate trust` before the commits.
- **Committed so far:** Phase 1 merged (decisions #554, `a62ead1c`):
  ADR-0100 restates `ci.test-gate-stage`; follow-up f215 (due 2026-12-16,
  a lower bound: move to 7 days after the last of the three merges).
- **Uncommitted, one worktree per repository, branch `build/skip-local-tests`
  each, made from origin/main with `--no-track`:**
  - `~/Developer/Perso/greenbelay-wt-skip-local-tests`: `greengate.conf`
    (declared `pre-commit cargo-test` replaced by `skip  cargo-test`),
    `AGENTS.md` (`## Tests` appended after the generated block), this
    pointer plan (Phase 2).
  - `~/Developer/Perso/relais-wt-skip-local-tests`: `greengate.conf`
    (declared `pre-commit cargo-test` and its comment replaced by
    `skip  cargo-test`; plugin-test and onBusy comments no longer name
    cargo-test), `AGENTS.md` `## Tests`, pointer plan (Phase 3).
  - `~/Developer/Perso/greengate-wt-skip-local-tests`: `greengate.conf`
    (both `test-selected` lines gone, `set mode maintenance` kept,
    `skip  cargo-test` added, onBusy comment now names clippy only),
    `AGENTS.md` `## Tests`, pointer plan (Phase 4).
- **Learned:** a commit that changes `greengate.conf` is blocked until the
  person runs `greengate trust` (docs/trust.md: accepting is theirs).
  Explicit `amont run --stamp cargo-test` ignores the skip
  (`run_stamp.rs:92-119`), so relais verification keeps working; greengate
  needs `skip cargo-test` because the built-in stands down only while a
  `test-selected` declaration exists (`project_mode.rs:109-130`). Panel
  carried item: Code review reason reads "config and markdown only".
- **Next action:** once the person has run, for each of the three
  worktrees, `greengate trust`: in each worktree run `greengate agents-md`
  (regenerates the hooks block; stage AGENTS.md/CLAUDE.md if changed), then
  `greengate list --stage pre-commit` / `--stage pre-push` (expect
  `cargo-test ⊘ skipped via greengate.conf`, no `test-selected`), commit
  (`build: skip the local test gate`), in greenbelay also run
  `amont run --stamp cargo-test` and `amont stamps --json` (relais path
  proof), then F4b implementation review per repo (`greenbelay
  review-brief --plan <pointer>`), a closing commit with the review record,
  `amont land --json`, PR, `merge-when-green`. Then tick Phases 2–4 and
  record Verification in the canonical plan through one decisions docs PR,
  and set `status: done` there.
