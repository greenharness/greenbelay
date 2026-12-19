---
status: done
branch: prog/follow-ups/t74-advise-slot-run-detach
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t74-advise-slot-run-detach
---
# advise slot run --detach

## Goal

Agents skip the queue with `now` instead of joining it in the background
(t41: 87 `now` rows, 7 of 19 ceilings followed by a `now`). Answer: yes,
`heavy-build-unqueued` advises `slot run --detach -- <cmd>`.

## Steps

1. In `heavy_build_unqueued.rs`, the bare remedy says that after exit 75 the
   command is rerun as `<gate> slot run --detach -- <cmd>` (queued as a
   worker, prints its log path, exits 0), before `--now`; the `--now` remedy
   offers the same `--detach` form beside the plain queued form. `--detach` is advised only to a gate at 6.16.0 or newer (its own version
   check); `--now` keeps its 5.0 check.
2. Unit tests and corpus cases pin the text.

## Non-goals

No session-state rule pairing a ceiling with the next `now`: the rule sees one
command; the recount after install measures the effect.

## Verification

`cargo test -p greenbelay-guard`: 1102 passed, including `the_advice_offers_detach_after_a_ceiling_and_beside_now` and the two new `nomatch … --detach` corpus cases.

## Code review

greenbelay: none — one advice string and its tests.

## Outcome

Ticket scope: `GREENGATE_ON_BUSY=now` is not seen by the rule (an
environment variable, not a command word); the skills that teach `slot run`
live outside this repository.


## Implementation review

- implementation-review round 1: approve-with-changes; doc, assertion and a 6.16 version gate for `--detach` fixed.
- Delta: approve-with-changes; the same-line reason on `let _` and the Verification wording fixed.
