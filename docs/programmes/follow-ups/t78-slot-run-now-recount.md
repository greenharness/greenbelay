+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: lower: after a ceiling, `now` followed 2 of 14 times on 12-23 (7 of 19 before); `now` rows 53 (87), still most runs on busy days.

Measured 2026-12-29 by the agent. greenbelay 6.39.0 is installed. The advice
shipped in 6.35.0, first seen on this host 2026-12-19 (a Saturday), with
greengate past the 6.16 it needs. The first workday after, 12-21, was too quiet
to judge (20 `slot run` rows against 126), so the headline day is 12-23, the
busiest after the install; the others are beside it. Window: 08:00 to 20:00 CET
of `~/.local/state/greenharness-slots/waits.jsonl`.

| | 12-17 (before) | 12-21 | 12-22 | **12-23** | 12-24 | 12-28 |
|---|---|---|---|---|---|---|
| `slot run` rows (no release lines) | 126 | 20 | 61 | **90** | 79 | 57 |
| `slot run` `now` rows | 87 | 2 | 41 | **53** | 9 | 6 |
| share of `slot run` rows | 69% | 10% | 67% | **59%** | 11% | 11% |
| foreground ceilings | 19 | 1 | 11 | **14** | 11 | 0 |
| followed by `now` within 60 s | 7 | 0 | 2 | **2** | 0 | 0 |

Recipe: a row is a line whose `outcome` is not `released`, `tool` is
`greengate slot run`. A foreground ceiling is `end: ceiling` with `waited_ms`
under 1800000 (a longer one is a detached worker). A ceiling is followed when a
`now` row with the same `session` or `repo` is 0 to 60 s after its `at_ms`. It
gives t41's 87 and 7 of 19 for 12-17.

Verdict: the advice works on the reaction to a ceiling, and weakly on `now`
chosen up front. It was delivered (163 hook messages in the transcripts of
these days), and the commands typed in them show `--detach` in use: 9, 28 and 5
on 12-22, 12-23 and 12-24, beside 29, 51 and 9 `--now`. The low shares of 12-24
and 12-28 are not credited to it: traffic differed, and greengate's
second-holder floor (released 12-24) changed admission. No follow-up: the
open point on `now` runs and load is already in the fog of greengate's
host-slot-admission map.
