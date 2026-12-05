+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: `owner claim` and `owner release` off unix say the owner feature is unix only; a hook write with no registered caller makes no record and journals `work-owner unknown` once.

The cause was `host_session::caller()` finding nothing off unix (`own_parent`
is `None`), which both commands reported as "no Claude Code session above this
process". `no_session_message(on_unix)` in `crates/greenbelay-guard/src/owner/cli.rs`
now names the platform off unix, with a unit test of both texts and a Windows
compile check (`cargo check --target x86_64-pc-windows-gnu`). Hook answer: a
write off unix makes no record and journals `work-owner unknown` once per
session (the existing `claim_worktree` path, unchanged), pinned by the ungated
`tests/owner_off_unix.rs`. Plan: `docs/plans/2026-12-05-owner-off-unix.md`.
