+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
due = "2026-12-26"
+++
# Count a week of records and rules-moved carries

## Question

Do ADR-0118's carries fire, and do they stay rare? Count a week of journal
outcomes `reviewed-by-patch-records-moved` and `reviewed-by-patch-rules-moved`
against full profile re-runs, and decide whether to keep them.

## Look at

- The greenbelay journal from the release carrying PR #570 (v6.36.0, the
  first tag containing 500536f6).
- `docs/plans/2026-12-19-review-survives-edits-never-read.md`.

## Answer looks like

- The three counts over one week, with the window, and keep or drop.

## Done when

The counts and the decision are in this ticket's Resolution.
