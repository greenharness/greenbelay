---
canonical: decisions:docs/plans/2026-12-04-exit-5-readers.md
phases: [2]
status: done
ticket: decisions:project-modes/t24-exit-5-readers
canonical-plan-id: p-01M8ZHD7M6M9CJJV82P9SAM7B8
---
# Land's readers know exit 5 (pointer)

Part of [Land's readers know exit 5](https://github.com/fredericrous/decisions/blob/main/docs/plans/2026-12-04-exit-5-readers.md).
This repository carries Phase 2: `land-retry` judges a receipt whose status is `answer-needed` as `Held`, since nothing was pushed.

## Code review

- greenbelay: backend, lang:rust (unix and tui left out: no flag, output or exit code changes, only a hook's journalled verdict)

## Implementation review

- implementation-review (opus): approve-with-changes, 62k, 34 s; deliberate: the pack refresh rides this branch (worktree-task Start, said in the PR body); the red run is in the PR body.
- backend (sonnet): approve-with-changes, 44k, 16 s; deliberate: the comment already names greengate 6.9.0, `Held` stays silent like `refused`.
- lang:rust (sonnet): approve, 38k, 11 s; deliberate: "no commit left" means nothing reached the remote, as the module doc says.
