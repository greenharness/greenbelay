---
canonical: decisions:docs/plans/2026-12-04-exit-5-readers.md
phases: [2]
status: active
ticket: decisions:project-modes/t24-exit-5-readers
canonical-plan-id: p-01M8ZHD7M6M9CJJV82P9SAM7B8
---
# Land's readers know exit 5 (pointer)

Part of [Land's readers know exit 5](https://github.com/fredericrous/decisions/blob/main/docs/plans/2026-12-04-exit-5-readers.md).
This repository carries Phase 2: `land-retry` judges a receipt whose status is `answer-needed` as `Held`, since nothing was pushed.

## Code review

- greenbelay: backend, lang:rust (unix and tui left out: no flag, output or exit code changes, only a hook's journalled verdict)
