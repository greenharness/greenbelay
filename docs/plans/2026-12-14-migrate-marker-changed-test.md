---
status: done
branch: prog/follow-ups/t50-migrate-marker-changed-untested
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t50-migrate-marker-changed-untested
plan-id: p-t50-migrate-marker-changed-test
---
# Test the marker_changed() calls in migrate.rs

## Goal

Deleting the `marker_changed()` calls in `migrate::run` fails a test.

## Decisions

- An integration test in its own process (`crates/greenbelay-guard/tests/marker_cache.rs`,
  one `#[test]`): it points `CLAUDE_CONFIG_DIR`, `HOME` and the git config
  variables at a scratch directory, reads a legacy key through
  `gitconfig::values`, runs `migrate::machine_in` forward then in reverse, and
  reads again. The snapshot is left stale on purpose, so only the cached
  "done" answer decides the result.
- No production seam. The two calls of each pair are redundant with each other
  in a single thread (nothing reads between them), so the test fails when a
  pair is removed, not when one call of a pair is. Removing one alone is
  observable only by a concurrent reader between the two calls; the risk is a
  reader in another thread caching a stale answer in that window, left uncovered.

## Verification

- `cargo test -p greenbelay-guard --test marker_cache`: passes.
- Forward pair of `marker_changed()` deleted: fails at "the forward run left a
  cached \"not done\" answer behind".
- Reverse pair deleted: fails at "the reverse run left a cached \"done\" answer
  behind".

## Implementation review

- Round 1 (opus): approve-with-changes; verification outcomes recorded, and
  `GIT_CONFIG_PARAMETERS` / `GIT_CONFIG_COUNT` cleared in the test.
