---
status: done
branch: prog/follow-ups/t34-cargo-test-locked-parity
repos: [greenbelay]
ticket: greenbelay:follow-ups/t34-cargo-test-locked-parity
---
# The pre-commit cargo-test declaration drops `--locked`, like CI's test step

## Decision

Remove `--locked` from the `pre-commit cargo-test` declaration in
`greengate.conf`; leave CI alone. Adding `--locked` to CI would trade one
warning for another: greengate's `builtin_matches` for `pre-push-cargo-test`
accepts only `--workspace` and `--all-features`, so a `--locked` step gets
"CI skips this step on a signature of a different command". Job `msrv`
(`cargo ... --locked`) already holds the lockfile.

## Phase 1

- `greengate.conf`: declaration is `cargo test --workspace --all-features`; a
  comment says why it has no `--locked`.
- Verified with greengate built from source: `tree-parity` prints nothing with
  the change, and the parity warning with `--locked` put back.
