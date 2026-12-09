+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
due = "2026-12-16"
+++
# Drift known writers: the week-one recount

## Question

A week after t10's release (6.28.0, PR #427): how many
`home-fingerprint-drift` paths were listed against counted? Does a live
plugin refresh change only the 5 cut keys, and does greengate write only
`trusted` and `knownidentity`? The agent judges, on request.

## Look at

- `~/.claude/greenbelay/journal.log*` since the install of 6.28.0; the journal
  says `broken` for both listed and counted
- `t10-drift-known-writers.md`, Resolution

## Answer looks like

The two counts and yes or no for each writer, with a ticket for any write the
cut keys do not cover.
