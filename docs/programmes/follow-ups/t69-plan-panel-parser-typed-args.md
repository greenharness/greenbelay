+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# plan-panel's parser: typed arguments, `--`, and one flag list

## Question

plan-panel's argument parser keeps the round as a number and the seat flags
loose. It does not handle `--` or a lone `-`, and an unknown flag outside
`--seats` still exits 1 where `--seats` exits 2. The help guard and the parser
each keep their own list of flags. Should the parser use a typed `Round` and
`SeatsArgs`, handle `--` and `-` the same way on every path, and read one
shared flag list?

## Look at

- `greenbelay plan-panel` (greenharness/greenbelay#545) and
  `docs/plans/2026-12-17-plan-panel-seat-prompts.md`, its Implementation review
  section, where these were carried as `deliberate: follow-up`.
- The Resolution of `t11-plan-panel-seat-prompts` in the decisions repository's
  mechanical-verbs programme.

## Answer looks like

A PR with a typed `Round` and `SeatsArgs` and one flag list shared by the help
guard and the parser. Tests cover `--` and a lone `-`, and an unknown flag
exits with the same code with or without `--seats`. The seat output and the
open-choice JSON do not change.

## Resolution

gist: plan-panel reads its command line in one pass over a typed flag table (`Switch`/`Valued`, `Round`, `SeatsArgs`); `--` and a lone `-` are operands on every path, an unknown option exits 2 with or without `--seats`; seat output and open-choice JSON unchanged.

Answer: yes, to all three. The help guard is gone: help is recognised in the one parse loop, in option position only, and still wins over every other flag and error. A bad `--round` stays a message until the mode checks have spoken, so error precedence is unchanged. Tests cover `--`, `-`, `--terms -h`, `-C -h`, `--seats=1` and the precedence. Left as it was: `plan_seats::seats` still takes a `u8`. A `cmp` of seat output against a build of `main` was not run; the seat tests pin it.

