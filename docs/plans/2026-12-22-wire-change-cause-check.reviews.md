# Full reviews: wire change-cause into CI

All panel seats ran on sonnet.

## Round 1 (5 approve-with-changes)
All findings applied: recount diff flags and deleted plans, exit codes other
than 0/1, zero denominator, workflow permissions, timeouts and fetch depth, a
scratch PR that exercises the red path, the CI next step, rollback.

## Round 2 (5 approve-with-changes, then backend approve)
Applied: the script test never runs a stale binary (lang:python, high; moot
after the redesign, which stubs the binary).

Carried into implementation:
- platform: the CI job's own cache key (moot: no build); capture stdout and
  stderr and keep the exit code (in the body).
- tui: fence the summary as `text`; the CI line supersedes "Then rerun"
  (in the body).
- unix: remove the worktree on every exit path (in the body); failure reason on
  stderr, exit 2 for a bad month (in the body).
- lang:python: tests for git error, non-JSON output, malformed month (in the
  body).
- backend: name `greenharness.toml` and the inter-crate pins in Phase 0; say
  that a PR editing the workflow escapes the check; say the pinned checker
  goes stale until a release and a bump; the rebase test's stub records
  `git diff --name-only <base>...HEAD`.

## Codex (approve-with-changes)
- high: a PR build breaks ADR-0111. Applied: release, then download.
- high: `<merge>^1` misses a rebase merge's commits. Applied: PR head,
  three-dot diff.
- medium: a retrospective refusal is not proof of a red merge. Applied:
  "candidate escape".
