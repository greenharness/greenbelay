+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Advise `slot run --detach` after a ceiling and on a heavy `now` run

## Question

greengate's host-slot-admission t41 (2026-12-18) counted 2026-12-17: 87
`greengate slot run` rows ran with `now` (20 on 2026-12-10), 15 detached runs
in 7 days, and 7 of 19 foreground ceilings (exit 75 at the caller's 90 s) were
followed within a minute by a `now` from the same session or repository. Agents
skip the queue instead of joining it in the background. greengate's own rerun
hint becomes `rerun: <the exact command>` (decisions bounded-waits t12), so
the pointer to `--detach` has to live here and in the skills.

Should greenbelay, after a `greengate slot run` exits 75 and when a heavy
command runs with `now` (`--now`, `GREENGATE_ON_BUSY=now`), advise
`greengate slot run --detach -- <cmd>`? The skills that teach `slot run` say
the same.

## Look at

- `crates/greenbelay-guard/src/rules/heavy_build_unqueued.rs` and its corpus
  cases; whatever rule flags `slot run --now` (t11 Phase 6 in greengate's
  host-slot-admission).
- greengate's host-slot-admission t41 Resolution (the counts and the recipe).

## Answer looks like

A merged greenbelay PR with the advice and corpus cases, released and
installed, and a recount on a workday after the install: `slot run` `now`
rows and ceiling-then-`now` pairs, beside t41's 87 and 7.
