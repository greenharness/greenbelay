---
status: active
branch: prog/follow-ups/f172-plan-review-no-match-prefilter
ticket: decisions:follow-ups/f172-plan-review-no-match-prefilter
repos: [greenbelay]
adrs: []
plan-id: p-01M9PVX2CBWCY5XCYH8ABM3FN1
---
# Plan-review no-match pre-filter

## Review panel
👉 **Decide:** none — approve if a byte pre-filter on `path=<plan> sha=` before the JSON parse is the whole fix.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet); codex skipped.
**Changed by review:** chunked byte search, not a whole-file read; filter only for plain-ASCII paths; spy-`Reader` red test and Cost row.
**Verdicts:** round 2: tui approve, backend, lang:rust, unix approve-with-changes; 9 carried; words 754 → 932 (×1.24); remove 0, merge 0.
📄 Full reviews: [2026-12-13-plan-review-no-match-prefilter.reviews.md](2026-12-13-plan-review-no-match-prefilter.reviews.md)

## Picture

```
 discover: 6,745 transcripts, newest first
   for each file:
     read bytes ──► contains "path=<plan>"? ──no──► skip (no JSON parse)
                                  │yes
                                  ▼
                    parse lines (completed_agents_resumable) as before
```

A transcript that never names the plan in a review block is skipped before any JSON is parsed.

## Goal
decisions follow-ups f172. With no match, `greenbelay plan-review record`
and `plan-apply` parse every 7-day transcript, side transcripts included
(f132/t15). Measured 2026-12-13 on 6.31.0: 6,745 candidates, 105–147 s
for a no-match `record`, against 8.8 s to `cat` the same files. The JSON
parse is the cost, not the read. After this change a file that cannot hold
a review of the plan is skipped on a byte search, and a no-match `record`
is within 2× of the scan of the top-level files alone (the pre-f132 set).

## Diagnosis
- `review_outcomes::collect` opens each candidate and hands it to
  `plan_review::completed_agents_resumable`, which `serde_json`-parses
  every line. A launch counts only when `plan_review::parse_blocks` finds
  `path=<plan>` right after `BLOCK_OPEN` (`<<<PLAN `) in its prompt
  (`b.path == plan`), and that prompt is a JSON string in the same file.
- So a file whose bytes do not contain `path=` followed by the plan path
  (as JSON writes it) cannot yield a `Launch` for that plan. Skipping it
  changes no result.

## Non-goals
- The 7-day window, the newest-first order and the current-body ranking.
- `--transcript <file>`: a named file is read as before (the filter only
  makes a non-matching named file return no launches faster; the result is
  the same empty list).
- A streaming or `mmap` reader, or a new crate (`memchr`): `str::contains`
  (two-way search) over a UTF-8-checked buffer is enough at 1–2 GB.
- The hook-side readers of `completed_agents_resumable`.

## Code review
- greenbelay: backend, lang:rust (unix, tui left out: no output, flag or exit code changes)

## Behaviour
- Before parsing, `collect` searches the file's raw bytes for the needle,
  in 1 MiB chunks overlapping by the needle's length less one (bounded
  memory). No match: `Ok(vec![])`, no
  parse. A match: the file is opened again and parsed by the streaming
  `BufReader` exactly as today (a second read only for the rare file that
  names the plan).
- The needle is `path=<plan> sha=`: `parse_blocks` takes the path as the
  text between `path=` and the last ` sha=` of the block. It is built only
  when the plan path is plain printable ASCII with no `"` or `\`, so its
  JSON form is the path itself, at any nesting depth. Any other path
  turns the filter off for that call, and every file is parsed as today.
- A read error during the search returns the same `io::Error` the open
  returns today, so `skipped <path>: <err>` and the `--transcript` error
  text are unchanged.
- The `holds-until:` comment in `discover` is replaced by a line naming
  the filter and its measured cost.
- Output, exit codes and the error text are unchanged. No progress line:
  with the filter, a no-match scan is the byte read alone.

## Phases
- [ ] Phase 1 — red test first, then the filter, one commit:
  `crates/greenbelay-process/src/review_outcomes.rs` (`collect`, `Reader`,
  a `needle` helper; unit tests: a stub `Reader` that sets an
  `AtomicBool` is not called for a file without the needle and is called
  for one with it (the result alone is empty either way, so it cannot go
  red); a needle spanning a chunk boundary is found; a `needle` table test
  (plain, `"`, `\`, control, non-ASCII → `None`)), `tests/review_outcomes.rs`
  if a CLI-level test is needed,
  `CHANGELOG.md` (Unreleased line)

## Decision log
- 2026-12-13 — f132's code already landed on main as `bc49b190` (ticket
  t15 of greenbelay's own follow-ups), with the Cost limit left open as a
  `holds-until:` comment; this plan starts from origin/main, not from the
  stale `greenbelay-wt-f132` branch (466 commits behind).
- 2026-12-13 — filter in `collect`, not in `discover`: one read per file,
  and `plan-apply` gets it through the same function.
- 2026-12-13 — the 2× limit is measured against the top-level-only scan:
  main's binary with `CLAUDE_CONFIG_DIR` pointing at a directory that
  links only the 7-day top-level transcripts (the pre-f132 candidate set,
  same code otherwise), interleaved with the branch on the real corpus,
  judged on user+sys CPU since the load average was 120–370.
- 2026-12-13 — no new crate: a `windows().any()` byte search; `memchr` is
  only transitive here and a direct dependency needs its own manifest
  note.

## Verification
| Check | Input | Expected | Actual |
| --- | --- | --- | --- |
| Red | unit test, stub `Reader` with an `AtomicBool`: a file without `path=<plan> sha=` | stub not called; called for the file with it | |
| Boundary | needle split across two 1 MiB chunks | found, parsed | |
| Match | file with the plan's `<<<PLAN path=… sha=…>>>` launch | same launches as before | |
| Escapes | plan path with `"`; with `é` | filter off, still found by the parse | |
| Error | `--transcript` naming a missing file; an unreadable candidate | same stderr text and exit code as main; scan continues | |
| Cost | no-match `record`, real `~/.claude/projects`, release builds: main, branch, top-level-only, interleaved ×3; user+sys CPU, wall, peak RSS (`/usr/bin/time -l`), largest file, files holding the needle (`grep -lF`) | branch ≤ 2× top-level-only CPU; if missed, a new `holds-until:` with its ceiling | |
| Real match | `record` on this plan (panel in a `subagents/*.jsonl`), branch binary | finds its rounds | |
| Suite | `cargo test -p greenbelay-process`, `tests/review_outcomes.rs`, `tests/plan_apply.rs` | 0 failed | |

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=55b63750f81b -->
