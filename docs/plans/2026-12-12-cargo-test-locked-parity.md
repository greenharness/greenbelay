---
status: open
branch: prog/follow-ups/t34-cargo-test-locked-parity
repos: [greenbelay]
ticket: greenbelay:follow-ups/t34-cargo-test-locked-parity
---
# CI's test step runs `--locked`, like the pre-commit declaration

## Decision

Add `--locked` to the CI test step; leave `greengate.conf` alone. The
declaration (`cargo test --workspace --all-features --locked`) is the stricter
one, and `--locked` on a test run only fails when `Cargo.lock` is out of date,
which job `msrv` already enforces; the other CI cargo steps use it too.

## Phase 1

- `.github/workflows/ci.yaml`: step command becomes
  `cargo test --workspace --all-features --locked`; the comment above it no
  longer says "no `--locked`".
- Verify: `greengate tree-parity` prints no warning for the test step.
