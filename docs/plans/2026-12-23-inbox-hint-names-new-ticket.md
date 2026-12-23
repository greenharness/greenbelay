---
status: active
branch: prog/follow-ups/pliant-crow-inbox-hint-names-relais-new-ticket
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/pliant-crow-inbox-hint-names-relais-new-ticket
plan-id: p-01MAG5PR8R3V9F27ZXYN97H9R4
---
# The inbox hint names relais new-ticket

## Review panel

👉 **Decide:** none — approve if the notice should name the command that allocates ticket ids.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet), codex (gpt-6-astra).
**Changed by review:** copy the line's text and commit before removing it; `--due`; single quotes; a scratch run of the command.
**Verdicts:** 3 approve, 2 approve-with-changes; 3 carried; words 394 → 484 (×1.23); remove 0, merge 0.
📄 Full reviews: [reviews](2026-12-23-inbox-hint-names-new-ticket.reviews.md)

## Picture

```
today   any session may file an orphan: as a task ticket in the plan's
        programme map, or else in docs/programmes/follow-ups/, ...
          -> the session picks an id itself

after   any session may file an orphan with `relais programme new-ticket
        <slug> --name '<name>'` (<slug>: the plan's open map, else
        follow-ups; add `--due <date>` for a due= line); once it exits 0,
        copy the line's full text into the ticket, commit it, then remove
        the line
          -> relais reserves the id and writes the file
```

The notice stops describing where a ticket goes and names the command that
puts it there.

## Goal

A session that reads the SessionStart inbox notice files an unfiled line with
the command that allocates ticket ids (decisions ADR-0116), instead of picking
an id by hand. A command that fails leaves the line in the inbox.

## Non-goals

- What the notice counts, shows or cuts, and its stances, are unchanged.
- greenbelay does not run relais, nor check its version. A relais older than
  v0.117.0 refuses the unknown verb, so the line stays in the inbox.
- The `worktree-task` skill's own filing steps live in another repository.
- In a repository with no map for the slug, `new-ticket` fails and the line
  stays in the inbox. The notice does not say how to create a map.

## Code review

- greenbelay: lang:rust, tui (backend, unix left out: one constant's wording, no data flow, no exit code or stream)

## Behaviour

`WHERE_TO_FILE` in `inbox.rs` becomes, on one line:

``with `relais programme new-ticket <slug> --name '<name>'` (<slug>: the plan's open map, else follow-ups; add `--due <date>` for a due= line); once it exits 0, copy the line's full text into the ticket, commit it, then remove the line``

Both blocks still end with it, and each drops the colon before it:

- orphans: `any session may file an orphan with …`
- fresh lines: `the lines of the cleared session's id are yours to file with …`

Nothing else in the notice changes.

## Phases

- [ ] Phase 1 — the constant, its two lead-ins, the tests and the release note: `crates/greenbelay-process/src/inbox.rs`, `CHANGELOG.md`

The pull request merges only after relais v0.117.0, the first with
`new-ticket`, is released.

## Verification

- `cargo test -p greenbelay-process inbox`: `fresh_lines_alone_say_where_to_file`
  pins the new ending in full, and the orphan test pins its new line in full.
  Both fail on the old text.
- `cargo test --test hook inbox` still passes.
- The built `greenbelay` binary, given a SessionStart payload for a scratch
  repository with one orphan and one fresh line, prints both blocks with the
  command.
- The printed command files a ticket: in a scratch repository with a bare
  `origin` and a follow-ups `map.md`, relais v0.117.0 run as printed, with
  `--due`, exits 0 and writes a file carrying the name and the date.
<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix,codex body-sha=63f169a3d6f4 -->
