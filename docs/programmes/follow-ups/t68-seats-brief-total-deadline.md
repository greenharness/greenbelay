+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# plan-panel --seats --brief: a total deadline

## Question

Each command the brief runs (`git ls-tree`, `greentopo relevant`, each
`greentopo resolve`) has its own 10 s deadline, but the brief as a whole has
none: up to 20 resolves can each take their full 10 s. Should the brief get one
total deadline, with whatever is left reported as `unavailable: <source>: <why>`?

## Look at

- `greenbelay plan-panel --seats --brief` (greenharness/greenbelay#545) and
  `docs/plans/2026-12-17-plan-panel-seat-prompts.md`, its Implementation review
  section, where this was carried as `deliberate: follow-up`.
- The Resolution of `t11-plan-panel-seat-prompts` in the decisions repository's
  mechanical-verbs programme.

## Answer looks like

A PR that bounds the whole brief, with a test where a stub greentopo hangs
on every resolve and the brief still ends within the total deadline, each
missed key reported as a gap. Or a closing note that says why the 10 s per
command is enough.

## Resolution

gist: `plan-panel --seats --brief` now has one 30 s total deadline (`GREENBELAY_BRIEF_TOTAL_DEADLINE_MS` shortens it in tests, clamped to 30 s): each command's 10 s is cut to what is left, and a source reached after it is spent is `unavailable: <source>: total deadline exceeded`; a hanging-resolve test pins it.

The command in flight when the total runs out reports its own timeout text; every later key is not tried. A spent deadline spawns nothing. See `docs/plans/2026-12-17-seats-brief-total-deadline.md`.
