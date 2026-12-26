---
canonical: decisions:docs/plans/2026-12-26-rust-repos-take-mode-job.md
phases: [4]
ticket: decisions:rnd-ci-rollout/t03-migrate-rust-github
canonical-plan-id: p-01MAQVYP50MFZB444WCP9MMQDE
status: active
---
# The Rust repositories take the mode job (greenbelay)

Part of [The Rust repositories take the mode job](https://github.com/fredericrous/decisions/blob/main/docs/plans/2026-12-26-rust-repos-take-mode-job.md).

## Code review

- greenbelay: platform (the rest left out: workflow files, no Python)

The branch also refreshes the vendored decisions pack, behind when it started: a
refresh rides the change at hand, never a sweep of its own.

## Implementation review

- implementation-review: approve-with-changes twice; every finding fixed. The stale comment in `greengate.conf` is a follow-up, since the plan bars that file. 149k tokens, 74 s.
- platform: approve, no finding. 76k tokens, 55 s.
