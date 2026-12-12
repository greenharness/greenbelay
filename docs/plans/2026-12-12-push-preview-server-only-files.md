---
status: active
branch: prog/follow-ups/f78-greenbelay-preview-prettier-only-push
repos: [greenbelay]
ticket: decisions:follow-ups/f78-greenbelay-preview-prettier-only-push
---
# push-preview: server-only files are not interface

## Goal

`is_ui_path` stops counting `*.server.{ts,tsx,js,jsx,mts,mjs}` files: the
React Router / Remix convention marks them as never bundled for a browser, so a
format-only reflow of them (ticket-vision f10) no longer holds a push for a
preview.

## Non-goals

No prettier-reproduction check; no change to the hold message; no `.server/`
directory rule (a possible follow-up). No setting brings a `.server.` file
back: `greenbelay.push-preview.ui` only decides whether the repository is held
at all.

## Phase 1

- `is_ui_path`: return false for a basename containing `.server.` with a
  script extension, before the `app/`/`src/`/`web/` test.
- Unit cases in the `is_ui_path` test: `app/lib/db.server.ts`,
  `app/routes/x.server.tsx` are not UI; `app/server.tsx`, `app/routes/home.tsx`
  stay UI.
- The corpus (`push-preview.cases`) judges command shapes, not paths, so it
  has no case for a path rule.

## Code review

- greenbelay: backend, lang:rust
