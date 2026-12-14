+++
type = "task"
mode = "afk"
status = "open"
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
