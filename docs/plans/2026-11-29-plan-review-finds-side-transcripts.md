---
status: done
branch: prog/follow-ups/t15-plan-review-record-ticket-agents
ticket: greenbelay:follow-ups/t15-plan-review-record-ticket-agents
repos: [greenbelay]
adrs: [ADR-0080]
plan-id: p-01M8J89ZK7NEYNP1DEPFX1NVXJ
---
# plan-review record finds side transcripts

## Review panel
👉 **Decide:** none — approve if widening `discover` to side transcripts, one shared error text, is the whole fix.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (all opus); codex skipped.
**Changed by review:** `plan_apply.rs` and one shared error text; `discover` reads `subagents/` itself; Cost, Rank and Error-text rows.
**Verdicts:** round 2: backend, lang:rust, tui, unix approve; 2 carried (no-config-dir wording, suite row wording); words 574 → 791 (×1.38, fixes to wrong statements); remove 0, merge 0.
📄 Full reviews: [2026-11-29-plan-review-finds-side-transcripts.reviews.md](2026-11-29-plan-review-finds-side-transcripts.reviews.md)

## Picture

```
 projects/<project>/
   <session>.jsonl                 discover read this ... and only this
   <session>/subagents/
     agent-<id>.jsonl              ticket agent panel: now read too
```

A ticket agent's reviewers sit one directory deeper than discovery looked.

## Goal
decisions follow-ups f132. `greenbelay plan-review record <plan>` and
`plan-apply <plan>` exit 1 ("no transcript from the last 7 days has a
completed plan-review of <plan>") for a programme ticket agent, whose panel
ran in its own side transcript. After this change both find it with no
`--transcript`. Ships as an unreleased fix in the next greenbelay patch;
no release in this plan.

## Diagnosis
- The lookup is `review_outcomes::discover`, shared by `record` and
  `plan-apply`. It lists `~/.claude/projects/<project>/*.jsonl` and nothing
  deeper. A ticket agent's transcript is
  `projects/<project>/<driver session>/subagents/agent-<id>.jsonl`
  (the layout `plan_review::session_side_transcripts` already lists, and the
  implementation-review hook has read since 6.7.0). The agent's panel
  launches sit only there, so discovery finds none and exits 1.
- Red loop: a transcript holding one completed `plan-review-backend` launch,
  written to `projects/p/sess/subagents/agent-a1.jsonl`, with no top-level
  file: `plan-review record <plan>` (no `--transcript`) exits 1 today.
  `--transcript <that file>` works, which is the workaround t25/f131 used.

## Non-goals
- An explicit `--transcript <session>.jsonl` does not widen to its side
  files: a named file is read as named.
- The hook-side `on_plan_answered` record (reads the session's own
  transcript path from the payload).
- The 7-day window, the "current body first, then newest" ranking.

## Code review
- greenbelay: backend, lang:rust, unix (tui left out: no output line changes except the lookup's error text)

## Behaviour
- `discover` considers, per project directory, each `*.jsonl` there and
  each `<session>/subagents/*.jsonl` of the session directories under it
  (`discover` reads `<session>/subagents/` itself with `std::fs::read_dir`,
  only for entries whose `DirEntry::file_type()` is a directory, so symlinks
  are not followed; `plan_review::session_side_transcripts` swallows every
  read error and is left unchanged for its other callers). A missing
  `subagents/` (`ErrorKind::NotFound`) is skipped silently; any other read
  error prints `skipped <path>: <err>` to stderr like the rest of `discover`.
- Ranking is unchanged: a transcript that reviewed the current body beats
  one that did not, then the newest mtime wins. A side transcript is ranked
  by its own mtime (`symlink_metadata`, taken before the read), like any file.
- The 7-day age cut and the skip-if-nothing-can-outrank shortcut apply to
  side files the same way.
- The no-match error is one line, no backticks, from one shared
  `pub(crate)` function used by `record` and `plan-apply`; it names where it
  looked (the resolved `config_dir()/projects` path, not a literal `~/.claude`) and the next flag: "no transcript under <resolved projects dir> (sessions
  and their <session>/subagents/) from the last 7 days has a completed
  plan-review of <plan>; name one with --transcript".
- `plan-apply` gets the same lookup and the same text through the same
  functions.

## Phases
- [x] Phase 1 — red tests first, then the fix, in one commit:
  `tests/review_outcomes.rs` (record finds a reviewer in a side transcript
  with no `--transcript`; a side file under project `q` reviewing another
  plan is not picked and record exits 1; a NEWER top-level file reviewing a
  stale body loses to an OLDER current-body side file, mtimes via
  `File::set_modified`), `tests/plan_apply.rs` (`plan-apply` with no
  `--transcript` applies a patch read from a side transcript),
  `crates/greenbelay-process/src/review_outcomes.rs` (`discover`, its doc
  comment, the shared error text and `USAGE`),
  `crates/greenbelay-process/src/plan_apply.rs` (`load` uses the shared
  text; its `USAGE` if it describes discovery), `CHANGELOG.md` (Unreleased
  line)

## Decision log
- 2026-11-29 — widen `discover` only, not an explicit `--transcript`: a
  named file is the person's or agent's own choice and stays exact.
- 2026-11-29 — exempt from harness.change-targets-a-counted-cause
  (ADR-0079): a lookup that misses a documented transcript layout is a bug,
  not a new part.

## Verification
| Check | Input | Expected |
| --- | --- | --- |
| Red | side transcript only, no `--transcript`, `record` | exit 1 before, exit 0 and one row after |
| Apply | same shape, `plan-apply` | patch applied, merge row written |
| Rank | NEWER top-level file on a stale body + OLDER current-body side file | the side file's reviewer is recorded |
| Error text | no match, `record` and `plan-apply` | both print the identical new line, exit 1 |
| Cost | count and bytes of 7-day side `*.jsonl` vs top-level under `~/.claude/projects`; wall time of `plan-review record` before and after | counts recorded here (wall time not measured, see Observed) |
| Regression | Red-row input on the pre-fix binary, then the fixed one | exit 1 with the old text, then exit 0 and the row printed |
| Suite | `cargo test -p greenbelay-process`, `tests/review_outcomes.rs`, `tests/plan_apply.rs` | green |

## Observed
- Red/Apply/Rank/Error text: the new tests in `tests/review_outcomes.rs` and `tests/plan_apply.rs` read a side-only transcript, rank an older current-body side file over a newer stale top-level file, and print the identical no-match line from both commands; `cargo test --test review_outcomes --test plan_apply` green (also after the review fixes).
- Regression: the same tests fail on the old `discover`, which never listed `subagents/`.
- Suite: `cargo test -p greenbelay-process` green.
- Cost: under `~/.claude/projects`, 7-day `*.jsonl` files: 2511, of which 2254 are side transcripts. `discover` now lists newest first and skips unread every file that cannot outrank a current-body review in hand, so the usual case reads few files. The no-review case parses every file (a `holds-until:` comment names that ceiling). Wall time before/after was not measured: `record` writes ledger rows, so it was not run against real transcripts.

## Implementation review
- implementation-review: approve-with-changes; renamed `f`/`files` to `entry`/`entries`, `Observed` section added, plan wording fixed (`symlink_metadata`). 51k, 64 s.
- backend: approve-with-changes; named the deferral ceiling (`holds-until:`), named a `file_type` error, re-wrapped the usage line. 31k, 21 s.
- lang:rust: approve-with-changes; stable tie-break by path, one `is_jsonl` helper, `file_type` error named; per-entry errors in `subagents/` stay silent like the top level (deliberate). 30k, 18 s.
- unix: approve; usage line re-wrapped. 30k, 14 s.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=10daa595652b -->
