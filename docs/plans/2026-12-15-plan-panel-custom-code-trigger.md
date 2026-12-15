---
status: approved
branch: prog/follow-ups/f245-greenbelay-plan-panel-seats-the-stock-option-rule
repos: [greenbelay]
ticket: decisions:follow-ups/f245-greenbelay-plan-panel-seats-the-stock-option-rule
plan-id: p-01M9WC803VBD1D7FZ4FDSAE207
---
# plan-panel hands the backend seat the stock-option trigger

## Review panel

👉 **Decide:** none — approve if listing the trigger in `counts=` is enough for greenbelay's half.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1.

## Goal

ADR-0106 asks a plan that adds a script, service, operator or wrapper for a
`## Stock option` section, checked by the backend seat against the phase file
lists. `plan-panel` gives the seat no such list, so the check is advisory.
`plan-panel` line 1 now carries the trigger and whether the plan answers it.

## Phases

- [ ] Phase 1 — `crates/greenbelay-process/src/plan_review.rs`, `tests/plan_review.rs`, `docs/plan-review.md`, `CHANGELOG.md`

  `counts=` gains `custom-code:<phases|->` (phase numbers joined with `+` like `merge-candidates`, `-` when none; `custom-code` means a phase names such a file, not that it adds one; phases naming a `.sh .py .ts .go .rs`
  file outside test and fixture paths, or a Dockerfile) and `stock-option:yes|no`
  (a non-empty `## Stock option` section), after `steps`, before `merge-candidates` (which stays last); `Counts`
  JSON gains the same two fields.
  Newness is not decided here (no extra git call); the seat reads each listed
  phase. CRD, operator manifests and service directories are left to the seat.

## Contract

Additive: `counts=` and the `Counts` JSON gain fields; consumers key on names, not position.

## Non-goals

- The fields are inert until the seat prompt ships.
- The seat's own prompt (`plan-review-backend`, in the skills repository) is a
  follow-up: it reads `custom-code:` and `stock-option:` and asks the question.

## Verification

- `plan-panel` on a plan whose phases 2 and 3 name `scripts/merge-bot/merge.sh` and `Dockerfile` (`Dockerfile.test` excluded) and has no section prints
  `custom-code:2+3,stock-option:no`; with `## Stock option (none)` and text, `stock-option:yes`; an empty heading, `no`; with the section `stock-option:yes`; test and
  fixture paths only print `custom-code:-` (tests/plan_review.rs).

## Code review
- greenbelay: backend, lang:rust

<!-- panel: repos=greenbelay reviewers=backend,lang:rust body-sha=x -->
