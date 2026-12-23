---
status: done
branch: prog/follow-ups/f376-greenbelay-preview-server-suffix-constant
repos: [greenbelay]
ticket: decisions:follow-ups/f376-greenbelay-preview-server-suffix-constant
plan-id: p-01MAJ3KRFFCDG3CT5CGZ5SF0CJ
---
# Name the server-only extension list

## Review panel

👉 **Decide:** none — approve if a slice constant and four test paths are enough.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** the constant is a slice, so the mutation check fails the test.
**Verdicts:** 3 approve-with-changes, 1 approve; ⚠ codex: usage limit; words 218 → 232 (×1.06).

## Picture

```
 preview.rs, today               after this plan
 UI_EXTENSIONS      (named)      UI_EXTENSIONS           (named)
 inline list of 8   (unnamed)    SERVER_ONLY_EXTENSIONS  (named, same 8)
 test: 4 of the 8                test: all 8
```

The list only gains a name; the test gains the four extensions it lacks.

## Goal

The script extensions that make a `*.server.<ext>` module server-only are one
named constant, and the unit test asserts every one of them is not interface.

## Non-goals

No change in what `is_ui_path` returns, to the `.server/` directory rule, or to
any message or setting. No changelog line: nothing a person sees changes.

## Code review

- greenbelay: none — a list moved into a constant and four unit cases.

## Phases

- [x] Phase 1 — in `crates/greenbelay-process/src/preview.rs`, move the list in
  `is_server_only` into `const SERVER_ONLY_EXTENSIONS: &[&str]` (a slice, so the mutation check fails the test and not the build) beside `UI_EXTENSIONS`;
  add test paths app/lib/db.server.js, .jsx, .mts and .mjs to
  `ui_paths_are_recognised_and_docs_are_not`, so all eight are spelled out.
  The test names literal paths and does not iterate the constant, so dropping
  an entry fails it.

## Verification

| Check | Input | Expected | Observed |
|---|---|---|---|
| unit | `cargo test -p greenbelay-process ui_paths_are_recognised` | 1 passed | exit 0, `test result: ok. 1 passed` |
| mutation | the same with `mjs` removed from the constant | fails on `app/lib/db.server.mjs` | exit 101, assertion panic `app/lib/db.server.mjs`; list restored |

## Implementation review

- implementation-review: approve-with-changes; finding fixed (plan record); 70k tokens, 17 s.
- Candidates ruled fine (2): closure parameters in a tiny scope; no code finding.

## Full reviews (reference)

- backend: approve-with-changes, then approve on the delta (20k + 15k tokens).
- lang:rust, tui: approve-with-changes, same finding (16k, 13k).
- unix: approve (37k).
- codex: did not run, usage limit until 2026-12-26.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=752df8f26cac -->
