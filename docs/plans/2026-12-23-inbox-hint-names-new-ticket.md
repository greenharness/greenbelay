---
status: done
branch: prog/follow-ups/pliant-crow-inbox-hint-names-relais-new-ticket
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/pliant-crow-inbox-hint-names-relais-new-ticket
plan-id: p-01MAG5PR8R3V9F27ZXYN97H9R4
---
# The inbox hint names relais new-ticket

## Review panel

👉 **Decide:** none — approve if the notice should name the command that allocates ticket ids.
📍 greenbelay · 1 phase, done · next: merge once relais ships `new-ticket`. Panel: backend, lang:rust, tui, unix (sonnet), codex (gpt-6-astra).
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

- [x] Phase 1 — the constant, its two lead-ins, the tests and the release note: `crates/greenbelay-process/src/inbox.rs`, `CHANGELOG.md`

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

## Observed

| input | expected | actual |
| --- | --- | --- |
| `cargo test -p greenbelay-process inbox`, new tests, old text | the two pinned tests fail | 2 failed, 14 passed |
| the same, new text | all pass | pass |
| `cargo test --test hook inbox` | pass | pass |
| the built binary, a SessionStart for a scratch repository with one orphan and one fresh line | both blocks, each with the command | both, each with the whole sentence |
| the printed command with `--due 2027-01-15` and a name holding `$(x)` and backticks, scratch repository with a bare `origin` | exit 0, a file with the name and date | exit 0; `task`, `afk`, the name kept literally, `due = "2027-01-15"`, an empty `## Question` |
| the same with a slug that has no map | fails, nothing written | exit 2, nothing written |

The command ran on a relais built from 0b989860c, not on the v0.117.0 release:
`new_ticket.rs` and `ids.rs` there equal the v0.117.0 tag's.

## Decision log

- Carried, deliberate: an apostrophe in the name is a shell error, so the line stays; the text is copied in full anyway.
- Carried, deliberate: taking the inbox before filing is the read contract in `docs/index.md`; the old text left it out too.
- Carried, deliberate: an interrupted `new-ticket` names the reserved id and path on stderr itself.

## Implementation review

- implementation-review (opus): approve-with-changes: the results, the build used and the carried findings are recorded here; after the rebase, the Delta approve (88k + 17k tokens, 38 s + 16 s).
- lang:rust (sonnet): approve, and on the Delta (41k + 11k, 15 s + 6 s).
- tui (sonnet): approve, and on the Delta (46k + 11k, 30 s + 5 s).

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix,codex body-sha=63f169a3d6f4 -->
