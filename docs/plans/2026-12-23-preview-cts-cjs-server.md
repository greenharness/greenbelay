---
status: done
branch: prog/follow-ups/f373-greenbelay-preview-cts-cjs-interface
repos: [greenbelay]
ticket: decisions:follow-ups/f373-greenbelay-preview-cts-cjs-interface
plan-id: p-01MAHW1834812989S26859YJ0F
---
# `.server.cts` and `.server.cjs` are not interface

## Review panel

👉 **Decide:** none — approve if a `.server.` name alone marks a module server-only.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** nothing.
**Verdicts:** 4 approve; ⚠ codex: usage limit reached; words 253 → 253 (×1.00).

## Picture

```
 changed path          is_ui_path, today    after this plan
 app/db.server.ts      not interface        not interface
 app/db.server.cts     interface            not interface
 app/db.server.cjs     interface            not interface
 web/tailwind.config.cjs   interface        interface
```

Only modules named server-only move; a plain `.cts` or `.cjs` file stays
interface.

## Goal

`is_ui_path` returns false for `*.server.cts` and `*.server.cjs`, as it
already does for `*.server.ts`. React Router 7.18.5 (`@react-router/dev`)
matches server-only files with `/\.server(\.[cm]?[jt]sx?)?$/`, so these two
are never bundled for a browser.

## Non-goals

A plain `.cts` or `.cjs` file (no `.server.`) stays interface: it is not
server-only by name, and can change what a person sees
(`web/tailwind.config.cjs`, `web/postcss.config.cjs`). No other suffix, no change
to the `.server/` directory rule, the hold message or any setting.

## Code review

- greenbelay: none — two entries in a suffix list, covered by unit cases.

## Phases

- [x] Phase 1 — in `crates/greenbelay-process/src/preview.rs`, add `cts` and
  `cjs` to the suffix list in `is_server_only`; add unit cases
  (app/lib/db.server.cts and app/lib/db.server.cjs not interface;
  app/lib/db.cts and web/tailwind.config.cjs interface) to
  `ui_paths_are_recognised_and_docs_are_not`; add a `patch:` line under
  `## Unreleased` in `CHANGELOG.md`.

## Decision log

- 2026-12-23 — `.server.cts` / `.server.cjs` join the server-only suffixes;
  plain `.cts` / `.cjs` stay interface, decided-by: agent (ADR-0080).

## Verification

| Check | Input | Expected | Observed |
|---|---|---|---|
| unit, red first | `cargo test -p greenbelay-process ui_paths_are_recognised` with the new cases, before the list change | fails on `app/lib/db.server.cts` | 0 passed, 1 failed: panic `app/lib/db.server.cts` |
| unit | the same, after the change | passes | exit 0, `test result: ok. 1 passed` |

## Implementation review

- implementation-review: approve-with-changes; plan record and the `web/postcss.config.cjs` example fixed; 75k tokens, 18 s.
- Candidates ruled fine (2); no code finding.

## Full reviews (reference)

- backend: approve, no findings (23k tokens, 18 s).
- lang:rust: approve, no findings (20k, 19 s).
- tui: approve, no findings (22k, 16 s).
- unix: approve, no findings (19k, 12 s); confirm the test filter runs 1 test.
- codex (gpt-6-astra): did not run, usage limit until 2026-12-26.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=25b12f58eb34 -->
