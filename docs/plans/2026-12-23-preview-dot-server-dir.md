---
status: done
branch: prog/follow-ups/f372-greenbelay-preview-dot-server-dir
repos: [greenbelay]
ticket: decisions:follow-ups/f372-greenbelay-preview-dot-server-dir
plan-id: p-01MAGF372DOTSERVERDIRPREVIEW0
---
# A `.server/` directory is not interface

## Goal

`is_ui_path` returns false for any path with a `.server` directory segment
(`app/.server/x.ts`), as it already does for `*.server.ts` files: such a
module is never bundled for a browser.

## Non-goals

No change to the hold message, to the `*.server.*` file rule or to any setting.

## Phase 1

1. In `crates/greenbelay-process/src/preview.rs`, make `is_server_only` also
   true when a directory segment equals `.server`.
2. Extend `ui_paths_are_recognised_and_docs_are_not`: `app/.server/x.ts` and
   `web/app/.server/deep/y.tsx` are not UI; `app/server/x.ts` and
   `app/.servers/x.ts` stay UI.

## Verification

| Check | Input | Expected | Observed |
|---|---|---|---|
| unit | `cargo test -p greenbelay-process ui_paths_are_recognised` | passes | `ui_paths_are_recognised_and_docs_are_not` passes (ok, 324s) |

## Code review

- greenbelay: none — a small predicate with unit cases.

## Implementation review

- implementation-review: approve-with-changes. Fixed: `is_ui_path` comment, `## Code review` line format, status done. `deliberate: no hook run` — the predicate is a pure function whose unit test is the check; a hook run on a loaded host (load 900) adds nothing the test lacks.
