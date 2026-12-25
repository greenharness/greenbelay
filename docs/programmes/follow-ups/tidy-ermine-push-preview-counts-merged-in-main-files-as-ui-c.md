+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# push-preview counts merged-in main files as UI changes

## Question

Merging the default branch into an already-pushed docs-only branch makes
`push-preview` hold the push as an interface change. Seen on 2026-12-25 in
duro-app, `prog/follow-ups/fold-t49` (PR #264): the branch changed two
Markdown files, but its remote tip was 33 first-parent commits behind `main`, and after
`git merge origin/main` the land was refused with "No plan on
prog/follow-ups/fold-t49 names its ticket".

`base_over_tracking` in `crates/greenbelay-process/src/preview.rs` keeps the
tracking ref as the base when the pushed commit descends from it and the
default branch does not contain it. That is so here, so the diff
`<tracking>..<src>` held 75 `app/` files that were already on `main`.
The same tree rebased onto `main` was diffed from the merge-base and passed.
Should files the default branch already carries be left out of what the push
publishes?

## Look at

- `published`, `base_over_tracking` and `carries_ui` in
  `crates/greenbelay-process/src/preview.rs`.
- `crates/greenbelay-process/src/push_browser_check.rs`, which reads the same
  `carries_ui`.

## Answer looks like

A push whose only new interface files came in by merging the default branch is
not held, shown by a test with a merge commit. A branch that merges `main` and
also changes an interface file of its own, or resolves a conflict in one, is
still held, shown by a second test.
