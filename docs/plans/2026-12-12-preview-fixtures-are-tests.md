---
status: active
branch: prog/follow-ups/f77-greenbelay-preview-fixtures-are-tests
repos: [greenbelay]
ticket: decisions:follow-ups/f77-greenbelay-preview-fixtures-are-tests
plan-id: p-01M9M9N1ZSDT07EVCC1QAYT1H9
---
# push-preview treats a fixture as test code

## Review panel

👉 **Decide:** none — approve if two path rules in `is_test_path` are the whole ask.
📍 greenbelay · 1 phase · 1 release · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** a Verification line; a revert check; Non-goals names the precedence.
**Verdicts:** 2 approve, 2 approve-with-changes in round 1; all approve in round 2; 0 carried; words 96 → 188 (×1.96, fixes); remove 0, merge 0.

## Goal

`preview::is_test_path` also counts `__fixtures__/` (any depth) and `*.fixture.*`
as tests, so a fixture-only push under `app/` is not an interface change.

## Non-goals

No change to `features_block::is_test_path` (a different rule). The push-preview
corpus replays command lines, not changed paths, so the path cases are unit
cases in `is_ui_path`'s test (and a near-miss `src/fixtures/Hero.tsx` stays UI). Each path asserted as a test is a UI-extension file or under `app/`/`src/`, so it was UI before the change and the case fails without the new checks. The new checks run before the UI-extension early return, as `.test.` does.



## Phases

- Phase 1 — `crates/greenbelay-process/src/preview.rs` (`is_test_path`, its doc, unit cases) and the module doc in `crates/greenbelay-process/src/push_preview.rs`. Verify with `cargo test -p greenbelay-process preview` and clippy `-D warnings`, after reverting the two new conditions to confirm the new cases fail. Release with the next greenbelay version.

## Verification

- `is_ui_path("app/components/__fixtures__/deep/er/Card.tsx")` → false; `is_ui_path("src/board.fixture.ts")` → false; `is_ui_path("src/fixtures/Hero.tsx")` → true. Actual: run `cargo test -p greenbelay-process preview` and read the named cases at `crates/greenbelay-process/src/preview.rs` (about lines 2285-2303).

## Code review

- greenbelay: backend, lang:rust
<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=ad87abb92d48 -->
