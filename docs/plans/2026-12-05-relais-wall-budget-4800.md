---
status: done
branch: prog/follow-ups/t18-relais-wall-budget-4800
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t18-relais-wall-budget-4800
---
# Raise the relais wall budget to 4800 s

## Goal

Two relais verify runs on 2026-12-01 used all of `max_wall_seconds = 2400`
queued for the `heavy_local` lease. The person chose 4800.

## Non-goals

- Any other `[execution]` key, or the lease queue itself.

## Phases

- [x] Phase 1 — `relais.toml`: `max_wall_seconds = 4800` and a comment naming the reason; the ticket's Resolution

## Verification

- Phase 1: `relais.toml` parses and holds 4800 → `tomllib.load(...)['execution']['max_wall_seconds']` printed 4800.
