+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
due = "2026-12-28"
+++
# Recount `slot run` now rows after the detach advice

## Question

After the greenbelay release carrying the `--detach` advice (t74) is
installed, how many `greengate slot run` rows ran with `now` on a workday, and
how many foreground ceilings (exit 75) were followed within a minute by a `now`
from the same session or repository? t41 counted 87 and 7 of 19 on 2026-12-17.
Lower numbers say the advice works; the agent judges, on request.

## Look at

- Before-count: 87 `now` rows, 7 of 19 ceilings followed by a `now` (2026-12-17, greengate host-slot-admission t41)
- `waits.jsonl` under greengate's state directory and greengate's t41 Resolution for the recipe.
- The installed greenbelay version (`greenbelay --version`) must be the release after t74; if it is not, hold the count until it is.

## Answer looks like

A Resolution with the two counts for one workday after the install, beside 87
and 7, and a one-line verdict.
