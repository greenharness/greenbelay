---
status: active
branch: prog/scheduled-retro/t03-store-reads-become-queries
repos: [greenbelay]
adrs: [ADR-0088]
ticket: decisions:scheduled-retro/t03-store-reads-become-queries
plan-id: p-01M9KGAH5RGSPE2AJY3TSJXK7W
---
# Retro store reads become queries

## Review panel

👉 **Decide:** none — approve if a per-day session row in the roll-up is the right home for the 7-day answer.
📍 greenbelay · 4 phases · next: Phase 1. Panel: backend, architect, po, tui, unix, lang:rust (sonnet), codex.
**Changed by review:** `T <first-day> <counted-through>` makes older-binary and failed folds report partial; `D` rows drop the arm; stdout carries rows only.
**Verdicts:** round 2: 4 approve, 2 approve-with-changes; codex rework (1 rejected, 2 accepted); backend delta approve-with-changes; 8 carried; words 1255 → 1698 (×1.35); remove 0, merge 0.
📄 Full reviews: [2026-12-11-retro-store-reads-become-queries.reviews.md](2026-12-11-retro-store-reads-become-queries.reviews.md)

## Picture

```
 today                          after this plan
 -----                          ---------------
 retro --awk--> journal.log     retro --> flagged-sessions --+
        (3 days, then rotated)                               |
                                journal.log --rotate--+      |
                                          |           v      |
                                          |     rollup.log (D rows)
                                          +--------------+---+--> 7 days

 retro --cat--> review files    retro --> harness-review --reviewed
```

The retro used to read greenbelay's journal and review files itself; after
this plan it asks two published queries, and the roll-up keeps each
session's daily firings so the week survives rotation.

## Goal

The weekly retro reads two greenbelay stores directly, which
`harness.cross-tool-reads` (ADR-0088) forbids: it awks `journal.log` by column
for the sessions with the most deny and advise firings, and it reads
`harness-review/*.json` for `newest_model`. greenbelay publishes a query for
each, with `--json` and a `schema` field, so the retro can switch to them
(decisions scheduled-retro t01 rows 1 and 4). The flagged-sessions query must
answer for 7 days although the journal keeps about three, so the roll-up gains
per-day, per-session rows.

## Non-goals

- The retro script itself (dotfiles): its switch to these queries rides the
  programme's last ticket.
- No change to the roll-up's header (`greenbelay-rollup-v1`), its `R`, `K`,
  `C` rows, or `greenbelay rollup`'s output.
- No full session ids: the journal keeps the eight-character prefix, and so
  does the query.
- No change to what `harness-review` writes, `--check`, or the review itself.

## Code review

- greenbelay: backend, lang:rust, unix, tui, architect

## Behaviour

### The roll-up keeps per-session days

`rollup.log` gains two line kinds, additive under the same header (an older
binary carries them through a rewrite unchanged, as it does any unknown kind):

```text
D <day> <session> <outcome> <n>   live firings of one session on one UTC day
T <first-day> <counted-through>   first day of complete session counts; the watermark the last session-counting fold reached
```

- A `D` row counts the live-arm journal records of outcome `denied` or
  `advised` (`Bucket::Denied`, `Bucket::Advised`) with a non-empty session,
  above the same watermark floor as the `R` rows, so a record is counted once.
  `<day>` is its UTC day, `<session>` the eight-character prefix. In memory:
  `BTreeMap<(Day, String, String), u64>`; a malformed `D` line is carried as
  an unknown line, never parsed twice.
- `T`: the first fold that counts sessions sets `<first-day>` to the day after
  the prior watermark's day (that day was folded without sessions), or to the
  oldest counted record's day when the prior watermark was 0. Every
  session-counting fold sets `<counted-through>` to its new watermark. A fold
  that finds `W` above `<counted-through>` (an older binary folded in
  between) moves `<first-day>` to the day after the prior `W`'s day. `S` is not
  reused: it covers records no `D` row counted.
- A `rollup-failed` record (a generation deleted unfolded) moves
  `<first-day>` to at least the day after it, at the fold that folds the
  record; the query applies the same bound to unfolded ones, so a window
  across the loss stays partial.
- `D` rows older than 35 days before the fold's UTC day are pruned
  (`SESSION_DAYS_KEPT`); `WEEKS_KEPT` still governs `R`, `K`, `C`. Size: about
  20 sessions × 2 outcomes × 35 days ≈ 1,400 rows of 40 bytes, 56 KB, read
  whole by each query. The rewrite stays `write_atomic` under the lock.

### `greenbelay flagged-sessions`

```
greenbelay flagged-sessions [--days <n>] [--json] [--transcripts <dir>]
```

- The window is whole UTC days: today and the `n - 1` days before it (default
  7, `1 ≤ n ≤ 35`). The query function takes `today: civil::Day`; only
  `main.rs` reads the clock. Counts: the `D` rows plus the live journal
  records newer than the watermark, the split `rollup::load` makes, so a
  rotation between two runs changes nothing.
- One row per session with a firing in the window: `deny`, `advise`, `total`,
  and `transcript`, the one `<project>/<session>*.jsonl` file under the roots
  `transcript::roots` resolves (`--transcripts`, else its default), or `null`
  for none or several. Subagent transcripts are not matched. Ordered by
  `total` descending, then session.
- Coverage: `covered_since` is the later of `T`'s `<first-day>` and the oldest
  kept `D` day (fold day − 35); with `W` above `<counted-through>`, the day
  after `W`'s day; with no `T`, the day after `W`'s day, or the oldest journal
  record's day when `W` is 0. `complete` is `covered_since ≤ from`. A roll-up
  from before this release therefore reports `complete: false` until 7 days
  of session counts exist; a consumer prints that, never reads it as zero.
- JSON: `{"schema": 1, "days", "from", "to", "covered_since": day|null,
  "complete", "sessions": [{"session", "deny", "advise", "total",
  "transcript"}]}`.
- Text: stdout holds only rows, `session deny advise total transcript`,
  tab-separated, `-` for no transcript, the path last. stderr gets the window
  line, then `partial: counts start <day>` when incomplete, and `no firings in
  window` when empty. Plain text, no colour, the same bytes on a TTY and in a
  pipe. A closed stdout (EPIPE) ends quietly.
- Exit 0 on a report. Exit 1 when a journal generation that exists cannot be
  read (a missing one is no data), or the roll-up cannot be read or has another
  version, with one stderr line naming the file and the version found or the
  read error, and no rows. Exit 2 on usage, naming the flag: `--days must be
  1..35, got 0`.

### `greenbelay harness-review --reviewed`

```
greenbelay harness-review --reviewed [--json] [--out <dir>]
```

- Reads the review files in the reviews directory (`--out`, default
  `<journal dir>/harness-review`) and returns before any transcript scan or
  file write, as `--check` does.
- One entry per file, oldest first: `date` (the file stem) and `model` (the
  file's `model`, else `newest_model` for 2.47.0 files, through one reader
  factored out of `reviewed_model`), or `null`.
- JSON: `{"schema": 1, "reviews": [{"date", "model"}], "models": [distinct
  non-null, sorted], "unreadable": [file names]}`. Text: one tab-separated
  `date model` line per review on stdout, `-` for no model; each unreadable
  file on stderr as `unreadable: <name>`. An unreadable file never fails the
  query; no reviews directory gives empty arrays, exit 0.
- `--reviewed` with `--check`, `--model` or `--since`: exit 2, naming the
  flag (`--reviewed cannot be combined with --check`).

### Published

`docs/measuring.md` documents both queries: flags, the JSON fields, `schema`
1, the window and coverage rules, and the new roll-up line kinds in the
roll-up section. `schema` is an integer, like `plan-review stats --json`, which
the retro already checks.

## Phases

- [ ] Phase 1 — roll-up session rows: `crates/greenbelay-guard/src/rollup.rs` (`D`/`T` parse, render, fold, prune, a `sessions` reader over `Counted`), unit tests in the same file.
- [ ] Phase 2 — the flagged-sessions query: `crates/greenbelay-guard/src/flagged_sessions.rs` (window, merge, transcript lookup, text and JSON), `crates/greenbelay-guard/src/lib.rs`, `src/main.rs` (subcommand, usage, help), `tests/flagged_sessions.rs` (rotation and shape tests).
- [ ] Phase 3 — the reviewed-models query: `crates/greenbelay-guard/src/harness_review.rs` (`reviewed` listing, shared model reader), `src/main.rs` (`--reviewed`), `tests/harness_review.rs`.
- [ ] Phase 4 — docs: `docs/measuring.md`, `CHANGELOG.md` (a `minor:` note under `## Unreleased`; the repository has no `changes/` directory).

## Decision log

- 2026-12-11 — count by outcome bucket (`denied`, `advised`), not by stance as
  the retro's awk did, because a stance-`advise` record whose outcome is a note
  (`rules-checked`) told the session nothing.
- 2026-12-11 — drop the shadow arm, which the awk counted, because a shadow
  firing is never shown to the session.
- 2026-12-11 — the text output keeps stdout for rows and sends the window, partial and empty lines to stderr (unix), because the retro pipes it; the tui seat's wording is kept.
- 2026-12-11 — `D` rows keep the `R` rows' one-second watermark: two records in
  the same second split across a rotation count once. Codex asked for a
  record cursor; that redesign changes `R` too and is filed as a follow-up.
- 2026-12-11 — store per-day rows in the roll-up rather than a new file,
  because the roll-up already folds each generation once under a lock and a
  watermark; a second store would need both again.
- 2026-12-11 — `--reviewed` returns the reviewed `model`, not
  `newest_model`, because `model` is what a review covered and what greenbelay
  reads itself; the retro's model count moves with it.

## Verification

| Input | Expected | Actual |
| --- | --- | --- |
| a generation with deny and advise records of two sessions over 3 days, `fold_generation`, then deleted; `flagged-sessions --json` with a fixed `today` | both sessions with their counts; `complete` true once `T` reaches the window | |
| the same records, half folded and half in the journal; also folded as 1 and as 3 generations | the same output every time | |
| shadow records in the folded half and in the journal half | not counted | |
| a fold, then a watermark advanced with no `D` rows (an older binary), then a query and a new fold | `complete` false, `covered_since` the day after the gap; the new fold moves `<first-day>` there | |
| a pre-release roll-up (`S`, `W`, `R`, no `T`) | `complete` false, `covered_since` the day after `W`'s day | |
| a fold over a roll-up holding `D`, `T` and a malformed `D` line | rows kept, header unchanged, the malformed line carried once, `D` older than 35 days pruned | |
| `--transcripts` fixture with one and with two `<prefix>*.jsonl` matches | path, then `null` (`-` in text) | |
| text output piped and on a TTY; an empty window; `\| head -1` | same bytes, rows only on stdout, no ANSI; `no firings in window` on stderr; no EPIPE noise | |
| a roll-up of another version; `--days 0`, `36`, `x`; `--reviewed --check` | exit 1, one stderr line, no rows; exit 2 naming the flag | |
| `flagged-sessions --json` and `harness-review --reviewed --json` shape | `schema` 1 and every field above | |
| a reviews dir with a `model` file, a 2.47.0 `newest_model` file and a broken file; `--reviewed --json` | two reviews, `models` sorted, one `unreadable`; no file written | |
| built binary on this machine: the retro's awk restricted to the journal's span, and `flagged-sessions --json` | same sessions; each difference traced to a note outcome or a shadow record | |
| built binary: `harness-review --reviewed --json` | `models` equals `jq -r '.model // .newest_model'` over the same files, distinct | |

<!-- panel: repos=greenbelay adds=contract reviewers=backend,architect,po,tui,unix,lang:rust,codex body-sha=3fece5251fa5 -->
