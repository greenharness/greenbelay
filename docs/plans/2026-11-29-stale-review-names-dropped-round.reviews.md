# Full reviews: The stale review names its dropped round

## Round 1
- **backend** approve-with-changes (35k, 36 s). 1 [medium] scanner API unstated: accepted (via lang:rust's patch). 2 [medium] a pending round reads "not counted": accepted (lang:rust's wording). 3 [low] name only rounds at the pushed tree: accepted. 4 [low] Non-goal for `review=missing`: accepted. 5 [low] verification rows: accepted. 6 [low] remove the pack from Phase 1: rejected, the pack refresh is the worktree-task Start step, its own commit.
- **lang:rust** approve-with-changes (50k, 47 s). 1 [high] private `Scanned`, `resumable_rounds`, `dropped_in`: accepted. 2 [medium] pending wording: accepted. 3 [medium] tests for other repo, unlaunched agent, cap: accepted (cap as a formatter unit test). 4 [low] transcript order: accepted.
- **tui** approve-with-changes (25k, 24 s). 1 [medium] keep the delta command last: accepted. 2 [medium] name the tree: rejected, resolved by backend 3. 3 [low] next step in the sentence: accepted. 4 [low] `(N more not shown)`: accepted.
- **unix** approve (27k, 25 s). 1 [low] escape and cut ids: accepted.

## Round 2
- **backend** approve-with-changes (28k, 22 s). Round-1 all resolved. 1 [low] picture lacks the new tail: carried into implementation. 2 [low] older-tree and 64-cut test rows: carried into implementation.
- **lang:rust** approve-with-changes (26k, 18 s). Round-1 all resolved. 1 [medium] cut by `char`s, not a byte slice: carried into implementation. 2 [low] suite row removed: no edit.
- **tui** approve (24k, 14 s). Round-1 all resolved. 1 [low] picture tail: carried into implementation.
- **unix** approve (24k, 12 s). Resolved; no finding.

## Codex
- **codex** approve-with-changes. 1 [medium] an answer with no recognised marker (`toolUseResult: {}`) never reaches the SendMessage correlation, so it cannot be named as dropped: carried into implementation (the prefilter reads a `tool_result` line while a send is pending).
