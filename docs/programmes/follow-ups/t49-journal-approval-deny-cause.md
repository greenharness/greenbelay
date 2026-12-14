+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# The journal's approval deny carries no cause

## Question

t24 found 7 approval denies in `-wt-f…` worktrees of standing maps
(happier-wt-f05 six times, website-builder-wt-f89-red once) in the 14 h the
journal still holds. The journal line is a bare `push-preview deny`, so a
map-read miss (`… or git timed out`) cannot be told from a real cause such as
an unapproved plan. Should the deny line carry the `cause:` that `preview.rs`
already prints to stderr, so a later count can tell them apart?

## Look at

- `crates/greenbelay-process/src/preview.rs` (the `cause:` / `fix:` output)
- `crates/greenbelay-process/src/programme.rs` (`programme_cause`, `map_git`)
- `t24-programme-pass-miss-count.md` (Resolution, point 2)

## Answer looks like

Either the journal deny line carries a short cause (with a test), or a
recorded decision that stderr alone stays, with the reason.

## Resolution

gist: the push-preview deny journals the programme cause as its excerpt (the tail, 150 characters, so or git timed out survives the 200-character cap); stderr is unchanged.

The journal line for a push held by a rejected ticket now reads `cause: <tail>` in place of the command span, where the tail is the cause stderr prints, whitespace collapsed, and its last 150 characters behind `…` when longer. A map read that failed keeps its `or git timed out` words. A push that names no ticket keeps the bare span, so a later count can tell a read miss from a real cause. Pinned by `tests/preview.rs` (four tests, one of them a drive branch whose cause has no fix) and `push_preview.rs` (tail and stance unit tests). The plan is `docs/plans/2026-12-14-journal-approval-deny-cause.md`; the change is on its branch.
