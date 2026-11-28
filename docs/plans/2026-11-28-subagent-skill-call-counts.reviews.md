# Full reviews: A subagent's own skill call counts

Panel run by the f131 ticket agent (follow-ups drive, 2026-11-28), all seats
on opus, Codex last. `plan-review record` and `plan-apply` found no
transcript on their own (f132) and ran with `--transcript <this agent's
side transcript>`; the unmatched patches were applied by hand.

## Round 1
- **backend** approve-with-changes (32k, 44 s). 1 medium tie credit
  (accepted); 2 medium fixture first line (accepted); 3 medium per-reader
  tests (rejected: one payload test pins the shared field); 4 low suite
  green is no check (rejected, same reason); 5 low 7-day count (accepted).
- **lang:rust** approve-with-changes (41k, 68 s). 1 medium session = stem,
  `session_id` not compared (accepted); 2 medium bad-id unit test (accepted);
  3 low unreadable derived file falls to advise (rejected: unix 1 instead).
- **tui** approve-with-changes (32k, 37 s). 1 high missing derived file:
  name it, no re-run remedy (accepted); 2 low `Read:` only in confirm's
  Outside branch (accepted).
- **unix** approve-with-changes (37k, 43 s). 1 high regular file only;
  unreadable derived file counts as absent (accepted); 2 low compare
  `session_id` and `usable_id` (accepted in part: `usable_id` only).

## Round 2
- **backend** approve-with-changes (37k, 28 s): all resolved; new low:
  narrow the 7-day count to denies whose agent file holds the call
  (carried into implementation).
- **lang:rust** approve-with-changes (46k, 25 s): all resolved; new high:
  the rule cannot tell sent from derived nor name a missing path; carry it
  in `Bash`/`Context` (accepted, applied); new low: skip mode-000 as root
  (carried).
- **tui** approve-with-changes (36k, 16 s): resolved; new medium: keep the
  would-be path (same as rust high, carried); new low: say "not found or
  could not be read" (carried).
- **unix** approve (41k, 15 s): resolved; new lows: the wording (carried),
  the narrower 7-day count (carried).
- **backend** re-run on the final body: approve (39k, 67 s); new low: the
  source is a separate field (carried; the code does it).

## Codex
- approve-with-changes. 1 high: an incomplete scan (half-written last line,
  read-back budget) must not count as absent, or a live subagent file
  gives a false deny (accepted, applied). 2 medium: the negative pilot must
  remove every call, not only line 502 (accepted as a fix to a wrong
  statement).
- **backend** re-run after Codex: approve-with-changes (45k, 29 s); new
  medium: a call-less subagent file over 16 MiB advises (carried; measured
  2026-11-28: f120's file 2.8 MB, 1 of 8,287 subagent files over 16 MiB, 38
  over 4 MiB: the trade is accepted).
