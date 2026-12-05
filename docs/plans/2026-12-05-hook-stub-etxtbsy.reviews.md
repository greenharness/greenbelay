# Full reviews: Retry the hook stub's priming exec on ETXTBSY

## Round 1 (body 9cd19a90c602)

- backend: approve-with-changes. Verification section, accepted; retry bound, accepted; code-review reasons, accepted; placeholder, filled.
- lang:rust: approve-with-changes. Deterministic closure-seam test, accepted; cap spin cost, folded into the deadline; errno note, accepted.
- tui: approve-with-changes. Panic names stub, error, attempts, accepted.
- unix: approve-with-changes. The unchecked later exec as a non-goal, accepted; bounded loop, accepted.

## Round 2 (body c6405ff6f0e0, then 7acb4f0aebce)

- backend: approve-with-changes on c6405: a count cap is a hidden time bound, so a 10 s `Instant` deadline replaces it (accepted, an unverifiable claim fixed); on 7acb4f approve.
- lang:rust: approve. Carried: the other-error closure asserts exactly one call (already in the test).
- tui: approve. Rejected: "100000 yields take well under a second" (each try is a fork and exec; moot with the deadline).
- unix: approve. Carried: a comment that 26 is ETXTBSY on both targets (in the helper).
- backend, final: approve. Carried: say why the later unchecked exec is safe (it runs after the priming exec returned).

codex: skipped, a ticket session on a one-phase test fix.
