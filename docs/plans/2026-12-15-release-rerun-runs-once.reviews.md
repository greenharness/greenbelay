# Release rerun runs once per Release run: reviews

## Full reviews (reference)

- backend round 1 (17k, 23 s): approve-with-changes. 1 medium verification misses the group: extraction accepted, stall-free post-merge check replaced (no run exists yet); 2 low fail-closed: duplicate of platform 2; 3 low stale header comment: accepted.
- platform round 1 (15k, 26 s): approve-with-changes. 1 medium attempt-2 visibility assumed: poll accepted; 2 low fail-closed stated: accepted; 3 low attempt 2 shares the group: accepted; 4 low t54 RUN_ID empty: rejected (t54 sets it from inputs.run_id).
- backend round 2 (16k, 11 s): approve-with-changes. All three resolved. Carried into implementation: poll timeout outcome (warn, exit 0) and stub cases for the poll; line-order nit rejected.
- platform round 2 (13k, 9 s): approve. All four resolved. Carried into implementation: poll timeout outcome (fail visibly) and stub cases for the poll.
- Carried conflict, settled by the codex edit: a poll timeout fails the step with `::error::`. The rerun is already made, the next trigger's live check is unaffected by the exit code, and a red job is seen where a warning on a green one is not.
- codex final (high effort): approve-with-changes. 1 high: a poll timeout or lost POST answer lets a queued duplicate rerun, so the guarantee is bounded, not durable: applied. 2 medium: a check before classifying breaks t54's dry-run replay: applied (check moved just before the rerun).
- backend re-run on the codex edit (16k, 10 s): approve-with-changes. Codex findings resolved. Carried: poll stub cases (poll reaches 2, never reaches 2, failed live read); the Picture draws the check before classify (the built order is classify, then the check).
- platform re-run on the codex edit (13k, 9 s): approve-with-changes. Codex findings resolved. Carried: the same poll stub cases; poll every 5 s.
