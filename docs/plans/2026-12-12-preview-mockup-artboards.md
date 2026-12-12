---
status: done
branch: prog/follow-ups/f79-greenbelay-preview-mockup-artboards
repos: [greenbelay]
ticket: decisions:follow-ups/f79-greenbelay-preview-mockup-artboards
plan-id: p-01M9MAKAFHFJ61K1NFR3WMY3KR
---
# push-preview treats mockup artboards as design documents

## Review panel

👉 **Decide:** none — approve if one path predicate in `is_ui_path` is the whole ask.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** whole-segment matching; named test tables and negative cases; quoted-path gap recorded as a non-goal.
**Verdicts:** round 1: 3 approve-with-changes, 1 approve; round 2: 3 approve, 1 approve-with-changes (low, carried: literal paths in tests); words 174 → 286 (×1.64, fixes); remove 0, merge 0.

## Goal

`preview::is_ui_path` returns false for `*.dc.html` (any depth) and for any path under a `docs/mockups/` directory, so a push that only adds artboards, a `proposal.html` or a fixture there is not an interface change.

## Non-goals

No change to mockup mode (`mockups_dir`, the per-screen picked-mockup check): it reads the configured directory itself and is not touched. The configurable `greenbelay.preview.mockups` key is not consulted by `is_ui_path` (it takes a path only); the default `docs/mockups/` and the `.dc.html` suffix are the rule. A `.dc.html` file or a `docs/mockups/` path is a design document wherever it sits. `is_ui_path` has one caller (`preview.rs` line 324), so nothing else changes. Git's quoting of non-ASCII paths in the `--name-only` readers (no `-z`) is an existing gap for every path rule, left as is.

## Phases

- Phase 1 — `crates/greenbelay-process/src/preview.rs`: a `is_design_document` check beside `is_test_path`, called first in `is_ui_path`: `docs/mockups/` at the start of the path or after a `/` (whole components, case-sensitive), or a base name ending in the artboard suffix (dot dc dot html). Unit cases go in the two tables near `preview.rs` lines 2288 (UI) and 2305 (not UI). Module doc in `push_preview.rs` states the rule is fixed, not the `greenbelay.preview.mockups` key. Verify with `cargo test -p greenbelay-process preview` and clippy `-D warnings`, after reverting the check to see the new cases fail.

## Verification

- `is_ui_path("docs/mockups/triage/inbox.dc.html")` → false; `is_ui_path("docs/mockups/triage/proposal.html")` → false; `is_ui_path("web/docs/mockups/a.html")` → false; `is_ui_path("src/x.dc.html")` → false; a component and a stylesheet file under the mockups directory, and `is_ui_path("a.dc.html")` → false; `is_ui_path("src/Hero.html")`, an app route component, `is_ui_path("docs/mockups-old/a.html")` and `is_ui_path("mydocs/mockups/a.html")` → true. A mixed push stays UI because the caller takes any file.

## Code review

- greenbelay: backend, lang:rust
## Observed

- `cargo test -p greenbelay-process preview`: 21 passed; clippy `-D warnings` and `cargo fmt --check` clean. With the `is_design_document` call removed from `is_ui_path`, `ui_paths_are_recognised_and_docs_are_not` fails at `docs/mockups/triage/inbox.dc.html` (red proof), then the call was restored.
- Decision log: unix finding on git's quoted non-ASCII paths not fixed (pre-existing, every path rule); `file_types.rs` review-seat UI list not touched (out of scope).

## Implementation review

- implementation-review: approve-with-changes, then delta; Verification observed result added (this section).
- code-review backend: approve (round 1; `docs/mockups.html` case added; `.bak` case dropped, never UI).
- code-review lang:rust: approve; doc names design documents; const extraction `deliberate: one private three-line fn, directory stated in its doc`.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=3ade4a403a3f -->
