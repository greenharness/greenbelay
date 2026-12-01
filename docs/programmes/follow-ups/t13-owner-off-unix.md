+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# `owner claim` on Windows names the wrong cause

## Question

On Windows, `owner claim` says "no Claude Code session above this process".
The owner feature is unix only, so the message should say that. Does a hook
write off unix make a record, or journal anything?

## Look at

- `docs/plans/2026-11-24-one-owner-per-worktree.md`, `## Implementation review`
  (the review rebind, t02).
- The owner CLI's Windows branch in `src/`.

## Answer looks like

- `owner claim` on Windows says the feature is unix only.
- An ungated test: a hook write off unix makes no record and journals
  `work-owner unknown` once.
