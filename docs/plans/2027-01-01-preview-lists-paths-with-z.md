---
status: approved
branch: prog/follow-ups/portly-sail-greenbelay-preview-reads-name-only-paths-without
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/portly-sail-greenbelay-preview-reads-name-only-paths-without
---
# Preview lists changed paths with -z

## Goal

`published` in `preview.rs` reads changed paths with `--name-only` and no `-z`. Under the default `core.quotePath` a non-ASCII path arrives quoted, so `is_ui_path` does not judge it. Both listings (and the `mockup_screens` diff that shares the flaw) now pass `-z` and split on NUL.

## Non-goals

- Other `--name-only` readers outside the preview module.

## Phase 1

- `published`: add `-z` to the `diff` and `log` listings; split on NUL.
- `mockup_screens`: `-z` on the `diff` and on `has_artboards`' `ls-tree`; split on NUL.
- `tests/preview.rs`: three cases: `café.tsx` from the diff base, from the log base, and a `Café.dc.html` artboard staying in mockup mode.

## Verification

- The three new cases fail with the old listings (observed: both `published` cases and the mockup case FAILED) and pass with `-z`.
- `cargo test --test preview`: 123 passed.

## Code review

- greenbelay: backend (lang:rust, unix left out: a flag and a split)
