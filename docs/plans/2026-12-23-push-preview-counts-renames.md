---
status: done
branch: prog/follow-ups/f374-greenbelay-preview-rename-to-server-file
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/f374-greenbelay-preview-rename-to-server-file
plan-id: p-01MAHVRDP8FJ2023WJJ2BCMT93
---
# push-preview counts both paths of a rename

## Review panel

👉 **Decide:** none — approve if a rename should count both its old and new path.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet); codex: usage limit.
**Changed by review:** per-listing failing test; moved-package consequence stated; `log.follow=false` on the per-file log.
**Verdicts:** 6 approve-with-changes; 3 carried; words 350 → 468 (×1.34, fixes to wrong or unverifiable statements).

## Picture

```
 git mv app/routes/x.tsx app/lib/x.server.tsx

 before  diff --name-only
           app/lib/x.server.tsx  server only   not flagged
 after   diff --name-only --no-renames
           app/routes/x.tsx      interface     flagged
           app/lib/x.server.tsx  server only
```

The listing now names the old path, and that path flags the push.

## Goal

A push that renames a browser module to a path push-preview does not judge
as interface (`*.server.*`, `.server/`, a test or design path) is flagged for a
preview, as a plain deletion of that module already is (advised by default;
held under deny or with a picked mockup).

## Non-goals

- Changing which paths count as interface (`is_ui_path`).
- Mockup mode (`mockup_screens`), which looks for artboards at the pushed
  commit, so an old name has nothing to show there.

## Code review

- greenbelay: backend, lang:rust (unix, tui left out: no change to a command, flag or output)

## Behaviour

`published` lists a rename as a deletion of the old path plus an addition of
the new one (`--no-renames` on both the `diff` and the `log` listing). Each
path is then judged on its own, as today. So a rename counts when either path
is interface. Accepted consequence: an old path whose `package.json` moved with
it is judged by the nearest manifest left at the pushed commit, so moving a whole
non-UI package under `src/` or `app/` can now be held, as `git rm` of it already
is. This also holds under any `diff.renames` git config. The per-file `git log -p`
in `counts_as_ui` takes `-c log.follow=false`, so a user's `log.follow` cannot
turn the new path's addition back into a rename. The
`push-browser-check` gate reads the same list through `carries_ui`, so it
follows.

Decision (decided-by: agent, ADR-0080): both paths count. The old path was a
module a browser bundled, and removing it is a change a person could see.
Ignoring it would let a rename pass where `git rm` is flagged.

## Phases

- [x] Phase 1 — list both paths of a rename: `crates/greenbelay-process/src/preview.rs`,
  `tests/preview.rs`, `CHANGELOG.md`

## Decision log

- 2026-12-23 — Both old and new paths count, because a rename is a deletion plus
  an addition and a deletion of a UI path already counts.
- 2026-12-23 — Held: relais run-6634fa4aad2ef-3d5 ended budget_exhausted (wall
  clock, mostly host-slot queue). Its candidate is committed on this branch;
  `cargo test --features test-hooks --test preview` passed 111/111 by hand.
  Left: the full test gate, PR, merge and the ticket's Resolution.
- 2026-12-24 — Resumed in a new session; the branch already sat on `origin/main`,
  so the reviewed tree is unchanged. The full gate runs at the land.

## Verification

- Phase 1: `cargo test --features test-hooks --test preview` with a new case
  that pushes a `git mv` with unchanged content, `app/routes/x.tsx` →
  `app/lib/x.server.tsx`, where `x.tsx` is already on the remote before the
  rename: on a branch whose tracking ref holds it (the `diff` listing) and on a
  new branch, cut from a pushed `main` that holds it, of a remote with no `HEAD`
  ref (the `log` listing) → each push is advised. Removing `--no-renames` from
  `diff` fails the first, and from `log` fails the second. The reverse rename is
  also advised, as a control (it is already held today).
- Observed 2026-12-23 on the rebased tree, `-- renam` (4 cases), one flag
  removed at a time: without `--no-renames` on `diff` only the `_from_the_diff`
  case failed; on `log` only the `_from_the_log` case; with `log.follow=true` in
  place of `false` only the `log_follow_…` case. The whole preview file passed
  111/111 with all flags, before the rebase.

## Implementation review

- implementation-review: approve-with-changes; 3 plan-record findings, all fixed here (87k, 39 s).
- backend: approve; no findings (61k, 22 s).
- lang:rust: approve; no findings; `-z` parsing predates the diff (50k, 25 s).

## Full reviews (reference)

Round 1, all approve-with-changes.
- backend (sonnet, 33k, 47 s): medium, seeding and per-listing failure; applied.
- lang:rust (sonnet, 49k, 47 s): medium, same log case; medium, moved package.json consequence, applied.
- tui (sonnet, 43k, 34 s): low, "held" vs advised, applied; low, both listings' tests.
- unix (sonnet, 26k, 26 s): medium, `--name-only` without `-z` under core.quotePath, rejected as predating the ticket (leftover); low, `log.follow`, applied.

Round 2, both approve-with-changes; carried into implementation:
- backend (sonnet, 22k, 29 s): medium, no test for `-c log.follow=false`; low, "This also holds" reads ambiguously.
- lang:rust (sonnet, 21k, 22 s): medium, the same `log.follow` test.

Codex: `⚠ codex: exit 1, usage limit until 2026-12-26`, relaunched once.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=5759fac18ba1 -->
