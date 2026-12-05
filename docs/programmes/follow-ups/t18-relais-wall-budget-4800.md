+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Raise the relais wall budget to 4800 s

## Question

On 2026-12-01 two relais verify runs for blue-factory t40 spent the whole
`max_wall_seconds = 2400` waiting for the `heavy_local` lease, so no
candidate was judged. The person chose to raise the budget to 4800 s. The
raise was taken off PR #369 as out of its scope and never landed.

## Look at

- `relais.toml`, `[execution] max_wall_seconds` and its comment (the
  ledger's p90 of 1186 s for successful runs).

## Evidence

- Inbox line, 2026-12-01, from t40's relais runs (run-66188279ec598-36ec
  ran out of budget while queued).

## Answer looks like

- `max_wall_seconds = 4800`, with the comment naming the queued-verify
  reason, landed in its own PR; or the reason the budget stays recorded.

## Resolution

gist: `max_wall_seconds` is 4800 in `relais.toml`; its comment names the queued heavy_local verify runs of 2026-12-01.

The person chose 4800 s (80 minutes), twice the 2400 s that two blue-factory
t40 verify runs spent queued for the `heavy_local` lease. Nothing else in the
repository reads the value.
