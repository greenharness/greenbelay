---
status: done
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

- [x] Phase 1 — roll-up session rows: `crates/greenbelay-guard/src/rollup.rs` (`D`/`T` parse, render, fold, prune, a `sessions` reader over `Counted`), unit tests in the same file.
- [x] Phase 2 — the flagged-sessions query: `crates/greenbelay-guard/src/flagged_sessions.rs` (window, merge, transcript lookup, text and JSON), `crates/greenbelay-guard/src/lib.rs`, `src/main.rs` (subcommand, usage, help), `tests/flagged_sessions.rs` (rotation and shape tests).
- [x] Phase 3 — the reviewed-models query: `crates/greenbelay-guard/src/harness_review.rs` (`reviewed` listing, shared model reader), `src/main.rs` (`--reviewed`), `tests/harness_review.rs`.
- [x] Phase 4 — docs: `docs/measuring.md`, `CHANGELOG.md` (a `minor:` note under `## Unreleased`; the repository has no `changes/` directory).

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
- 2026-12-11 — implementation: the coverage clamp on the oldest kept `D` day
  is not built (round 2: it never applies); `covered_since` is the rule above
  without it. The coverage read lives in `rollup::session_counts_start`, beside
  the fold that writes `T`.
- 2026-12-11 — `--reviewed` refuses every option but `--json` and `--out`, and
  exits 1 when the reviews directory exists but cannot be listed.

## Verification

| Input | Expected | Actual |
| --- | --- | --- |
| a generation with deny and advise records of two sessions over 3 days, `fold_generation`, then deleted; `flagged-sessions --json` with a fixed `today` | both sessions with their counts; `complete` true once `T` reaches the window | `aaaa1111` 2 deny 1 advise, `bbbb2222` 2 advise, `complete` true, before and after both rotations (`the_week_survives_rotation_whole_or_half_folded`) |
| the same records, half folded and half in the journal; also folded as 1 and as 3 generations | the same output every time | the half-folded run gave the same sessions and counts; 1 and 3 generations gave equal `D` rows and `T` (`folding_one_or_several_generations_gives_the_same_session_rows`) |
| shadow records in the folded half and in the journal half | not counted | the shadow `bbbb2222` deny is absent in every run of the rotation test; unit tests show it uncounted in the fold and in the journal half |
| a fold, then a watermark advanced with no `D` rows (an older binary), then a query and a new fold | `complete` false, `covered_since` the day after the gap; the new fold moves `<first-day>` there | the query gives the day after `W` (`coverage_follows_t_and_reports_a_gap`); the new fold sets `<first-day>` to day+4 after a gap at day+3 (`a_fold_that_did_not_count_sessions_restarts_the_first_day`) |
| a pre-release roll-up (`S`, `W`, `R`, no `T`) | `complete` false, `covered_since` the day after `W`'s day | `complete` false, stderr line 2 `partial: counts start …` (`a_pre_release_rollup_reports_a_partial_window`); this machine: `covered_since` 2026-12-11, the day after `W` |
| a fold over a roll-up holding `D`, `T` and a malformed `D` line | rows kept, header unchanged, the malformed line carried once, `D` older than 35 days pruned | the parse/render round trip is equal, `bogus` appears once, the 36-day-old `D` row is gone (`session_rows_round_trip_prune_and_carry_a_malformed_line_once`); the header stays `greenbelay-rollup-v1` |
| `--transcripts` fixture with one and with two `<prefix>*.jsonl` matches | path, then `null` (`-` in text) | path for one match, `null` and `-` for two, the subagent file not matched (`transcripts_are_named_when_one_matches`) |
| text output piped and on a TTY; an empty window; `\| head -1` | same bytes, rows only on stdout, no ANSI; `no firings in window` on stderr; no EPIPE noise | piped: tab rows only on stdout, no ESC byte; an empty window prints `no firings in window` on stderr only; `flagged-sessions \| head -3` on this machine: exit 0, stderr holds only the window and partial lines. No TTY run: the code has no TTY branch |
| a roll-up of another version; `--days 0`, `36`, `x`; `--reviewed --check` | exit 1, one stderr line, no rows; exit 2 naming the flag | exit 1 naming `greenbelay-rollup-v9` and `rollup.log`, empty stdout; exit 2 `--days must be 1..35, got 0` (also `36`, `x`); `--reviewed --check`, `--model=x`, `--since`, `--rule`: exit 2 (tests; `--since` also on this machine) |
| `flagged-sessions --json` and `harness-review --reviewed --json` shape | `schema` 1 and every field above | `schema` 1 with `days`, `from`, `to`, `covered_since`, `complete` and each session's five fields; `reviews`, `models`, `unreadable` (`the_json_has_its_schema_and_every_field`, `reviewed_lists_the_models_…`) |
| a reviews dir with a `model` file, a 2.47.0 `newest_model` file and a broken file; `--reviewed --json` | two reviews, `models` sorted, one `unreadable`; no file written | two reviews, `["claude-one","claude-two"]`, `unreadable` `["2026-12-01.json"]`, file count unchanged; a `"model": null` file falls back; an unlistable dir exits 1 |
| built binary on this machine: the retro's awk restricted to the journal's span, and `flagged-sessions --json` | same sessions; each difference traced to a note outcome or a shadow record | over the records after `W` (2026-12-10): raw awk 325 sessions, query 322, 189 counts differ, all from stance-`deny`/`advise` records with outcomes `held`, `claimed`, `watched`, `pushed`, …; with `$5` denied/advised, live and a session, 1 of 322 differs by 1 (`af5aa161`, a live session that wrote a record between the two runs) |
| built binary: `harness-review --reviewed --json` | `models` equals `jq -r '.model // .newest_model'` over the same files, distinct | `["claude-opus-5-5","gpt-6.1-sol"]` from 3 files, equal to the jq |
| a `rollup-failed` record not yet folded, then the fold that folds it | the window across the loss stays partial | the fold moves `<first-day>` to the day after the record (`a_rollup_failed_record_moves_the_first_day_past_it`); the query reads the same bound from unfolded records in `rollup::session_counts_start` (no test of its own) |
| an unreadable journal generation; a missing one | exit 1 naming the file, no rows; no error | mode 000 `journal.log.1`: exit 1 naming it, empty stdout (test); missing generations give no error in every test |
| a rotation between the query's journal read and its roll-up read | the same counts as without the race | not driven as a race. `rollup::load` reads the journal first and the roll-up last, so a generation a fold deletes in between is in the roll-up; the half-folded and fully folded states give equal counts (rotation test) |
| `--days=3` | accepted | `days` 3 and the session listed (`days_takes_the_equals_form`) |
| two `flagged-sessions` runs | no file in the state dir changes | every file byte-identical before and after (`the_query_writes_nothing`) |

## Implementation review

- implementation-review (opus): round 1 approve-with-changes (1 blocking, 1 high); delta approve-with-changes: the plan record was fixed; `--out=` refused by `flags()` and `a`/`value` names are `deliberate: fail closed; mirrors flags()`. 109k+140k tok, 131+52 s.
- backend, architect, unix, tui (sonnet): round 1 approve-with-changes, delta approve; every finding fixed or documented. About 47-62k tok, 9-38 s each.
- lang:rust (sonnet): delta approve-with-changes; String outcome and String `parse_days` error `deliberate: validated at parse and shared constants; main.rs parsers return String`. 40+54k tok.

<!-- panel: repos=greenbelay adds=contract reviewers=backend,architect,po,tui,unix,lang:rust,codex body-sha=3fece5251fa5 -->
