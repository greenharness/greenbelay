# Full reviews: Retro store reads become queries

## Round 1 (body 0d0402576724, 1255 words)

- **backend** (sonnet, 21.6k, 39 s): approve-with-changes. 1 high: `T` overclaims coverage across older-binary folds (accepted). 2 remove `<arm>` in `D` (accepted). 3 size estimate (accepted). 4 verification rows for error paths and real data (accepted). 5 merge phases 3 and 4 (rejected: one PR already). 6 prune against the fold day (accepted). 7 `tui` in Code review (rejected: proposed by `plan-panel --code-review`, and text output changes).
- **architect** (sonnet, 18.6k, 19 s): approve-with-changes. 1 mixed binary versions undercount silently (accepted). 2 prune horizon is outside the coverage rule (accepted). 3 `T` semantics are ambiguous (accepted). 4 coupling is acceptable (note).
- **po** (sonnet, 16.4k, 19 s): approve-with-changes. 1 high: parity with the retro's awk (accepted). 2 high: the partial first week is not stated (accepted). 3 measure after release and a rollback trigger (rejected: the size estimate and `complete` already cover it). 4 shadow `D` rows (accepted). 5 phase order (rejected).
- **tui** (sonnet, 16.7k, 20 s): approve-with-changes. 1 high: the text layout (accepted, merged with unix 1). 2 explicit error lines (accepted). 3 unreadable files to stderr (accepted). 4 no colour, TTY equals pipe (accepted). 5 rows for text, empty and `--days` bounds (accepted).
- **unix** (sonnet, 16.5k, 19 s): approve-with-changes. 1 stdout for rows only (accepted). 2 tab-separated, `-` for null (accepted). 3 atomic rewrite (rejected: `write_atomic` already does it). 4 EPIPE (accepted). 5 exit codes (accepted). 6 `--transcripts` precedence (accepted).
- **lang:rust** (sonnet, 25.7k, 31 s): approve-with-changes. 1 high: `T` was counted from the wrong records, and `S` was not discussed (accepted). 2 inject `today` (accepted). 3 name the `D` key, a malformed line (accepted). 4 where the live-arm filter applies (accepted). 5 an unknown-version row (accepted).

## Round 2 (body 5f06382eae6d)

- backend: approve. New low: the clamp on the oldest kept `D` day never applies. Carried into implementation: the clamp is dropped in code.
- architect: approve. New lows: the same clamp; a `--days 35` test. Carried.
- po: approve. New lows: a test that an older binary carries `T`; the partial notice on stderr. Carried.
- tui: approve-with-changes. Medium: docs must say scripts read `--json` and check `complete`. Low: fixed window wording `window <from>..<to> (<n> days)`. Both carried into implementation.
- unix: approve. Low: assert that `flagged-sessions` writes no file. Carried.
- lang:rust: approve-with-changes. Low: the same clamp. Carried. Note: write with `writeln!` and treat `BrokenPipe` as a quiet exit.

## Codex (gpt, high effort): rework

1. [blocking] Same-second records split across a rotation count once. Rejected: the `R` rows share the one-second watermark, and a record cursor is a redesign of `R`. Logged in the Decision log and filed as a follow-up.
2. [high] A failed fold can hide a gap. Accepted: a `rollup-failed` record moves `<first-day>` past it.
3. [high] An unreadable journal gives a report. Accepted: exit 1.

## Backend delta (body 3fece5251fa5)

approve-with-changes. Medium: verification rows for the `rollup-failed` bound, the unreadable generation and the rotation race, and state the read order. Low: publish the one-second limit in `docs/measuring.md`. Both carried into implementation.
