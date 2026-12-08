+++
status = "standing"
+++
# greenbelay: follow-ups found while doing other work

## Destination

Every follow-up a session noticed outside its own task, and every measure a
plan scheduled for later, is either answered or closed as not worth doing.
Reached when no ticket here is open.

## Notes

- Filed from a session's inbox at its boundary (worktree-task Handoff), one
  task ticket per line, and from a plan's dated check (ADR-0077).

## Decisions so far

- [t07](t07-unqueued-on-greengate-only-hosts.md): a greengate-only host
  already confirmed; the unqueued advice names the gate found, says `--now`
  only from greengate 5.0, and marks an echoed command cut at eight words
  (#352).
- [t05](t05-clear-at-boundary-cap-test-flake.md): the cap test's clock was
  the Stop's 2-second deadline; the Stop tests pin
  `GREENBELAY_STOP_DEADLINE_MS` long, and the shipped deadline stays 2 s.
- [t02](t02-three-sessions-one-owner.md): owner records per worktree and
  ticket, read against Claude Code's session registry (an ADR-0039
  exception); the resume prompt is checked, and pushes are credited only on
  publication evidence (greenbelay 6.13.0).
- [t01](t01-push-browser-check-day-7.md): push-browser-check stays at
  advise on day 7 (57% passes, under 70%; 0 of 47 measured advices
  unreachable); day 14 is [t09](t09-push-browser-check-day-14.md), due
  2026-12-05.
- [t08](t08-changelog-keep-both-review-test.md): the CHANGELOG
  notes-moved key holds for a keep-both rebase and misses on a rule-file
  change or a heading put back; four tests (one a control), no production change.
- [t22](t22-programme-module-tidy.md): `repo_read` holds the three shared
  helpers (no `preview`/`programme` cycle); the map-read wait is bounded by
  the shared deadline (a late exit is now a miss); deadline tests added.

## Handoff

2026-12-08: a drive closed t25 to t29 (#415, #417, #418, #421, #423) and
released t26's preview fix as greenbelay 6.27.1 (#420). t29's message
change sits under `## Unreleased` and rides the next release. Nothing is
ready; t21 and t24 are due 2026-12-14.

Two tickets stay held:

- t20, at plan review: its final plan body (sha `f892d8b8`) was approved by
  backend only; the other five seats (architect, po, tui, unix, rust)
  reviewed the round-1 body. The plan is uncommitted in
  `greenbelay-wt-t20-features-block-runner-tidy` (plan-id
  `p-01M99PENQY7KJPMND9VYJVPQN8`). The person decides: accept the final body
  on backend's approval, or run a fresh panel on it. t29 found its ledger's
  round numbers sound.
- t10: its filing branch `prog/follow-ups/t10-drift-known-writers` (PR #348,
  merged) is still on origin and reads as in flight. Delete it and t10 is
  ready.

t13 is checked by cross-compiling only, never on a real Windows host.

## Not yet specified

- Whether the resume check should also read `implement <plan> in <repo>`
  prompts, and which record a plan maps to.

## Out of scope

- Nothing.
