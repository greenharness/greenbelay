# Full reviews: The CI test step runs the command its signature proves

## backend (sonnet-5-5)
- Round 1, approve-with-changes (40k tokens, 107 s): observe the new CI step
  (accepted); macOS leg gains the tests (accepted); no run covers the
  featureless build (accepted, stated in Behaviour).
- Round 2, approve (40k, 60 s): all resolved.

## platform (sonnet-5-5)
- Round 1, approve-with-changes (41k, 92 s): name both unix legs (accepted);
  require the ubuntu log (accepted); state a rollback (rejected: reverting
  two files needs no section).
- Round 2, approve-with-changes (29k, 46 s): the pre-merge check should read
  the macOS log too. Carried into implementation.

## codex (gpt-6-astra), approve-with-changes
- [high] drop `--locked` from the commit twin so the three command strings are
  identical. Rejected: `--locked` resolves the same graph and runs the same
  tests, and only refuses a stale lockfile, so a pass with it is a pass of the
  CI command. Removing it would let cargo rewrite `Cargo.lock` during a commit
  gate. `tree-parity`'s objection is to CI being stricter than the signature,
  which is the other direction.
- [medium] also observe a CI step skipped on the new twin's attestation.
  Carried into implementation: an attestation counts only on the platform that
  minted it, and this laptop is `x86_64-macos`.
