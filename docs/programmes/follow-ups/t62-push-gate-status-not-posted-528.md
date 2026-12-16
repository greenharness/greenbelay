+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Find why the push-gate status never posted on #528

## Question

PR #528 (merge c7af7250) merged on its 10 passing checks. In R&D mode green is
normally the `greensummit/push-gate` status, and that status never posted on
the PR. Why did it not post, and does the merge rule need it?

## Look at

- PR #528's status checks (`gh pr view 528 --json statusCheckRollup`).
- The push-gate status poster and its trigger in the CI config of greensummit
  and greenbelay.

## Answer looks like

- A named cause (a missing trigger, a skipped job, or a poster fault), and
  either a fix ticket or a recorded decision that the 10-check merge is the
  accepted rule.

## Resolution

gist: the status never posted because greenbelay's CI has no verify-only job to post it; the 10-check merge broke `ci.mode-decides-green`, and a fix ticket is filed.

- Cause: `.github/workflows/ci.yaml` has no job that verifies the head tree's
  push-gate attestations and posts `greensummit/push-gate`. `7642ca82`
  (2026-12-14) declared `rnd` mode, and greengate's AGENTS.md block says CI
  posts the status, but the workflow still runs the full suite on every pull
  request. Its only greensummit use is the `test` job's `attest` step
  (greensummit v2.0.0), which skips a test step and posts nothing; no
  workflow has `statuses: write`, and `greensummit/action.yml` has no status
  poster. `gh api .../commits/<sha>/statuses` is empty on #528 and on the
  later merges #527, #530 and #531, so it is not a one-off fault.
- The merge rule needs it: `ci.mode-decides-green` (ADR-0094) makes `rnd`
  green the `greensummit/push-gate` status alone, and a missing status waits.
  The 10-check merge of #528 (all `SUCCESS` or `SKIPPED`) was the
  `maintenance` reading, so it did not follow the rule; no decision accepts it.
- Follow-up for the reconciler: a task ticket to add the verify-only job
  (a greensummit status poster plus a greenbelay job with `statuses: write`
  that runs on pull requests), or to return greenbelay to `maintenance` until
  it exists. Until then, `merge-when-green` reads this repository's `rnd`
  PRs as waiting forever or falls back to the checks.
