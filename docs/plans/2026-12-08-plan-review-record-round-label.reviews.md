# Full reviews: plan review record names rounds truthfully

- backend: round 1 approve-with-changes (pilot vacuous, "body of body", `already recorded` untested, sha unnamed, review reason), all applied; round 2 approve. 48k/30k.
- lang:rust: round 1 approve-with-changes (pilot, wording, tests, sha), applied; round 2 approve-with-changes. 55k/38k.
- tui: round 1 approve-with-changes (wording, sha, body 2 label, skill quote), applied; round 2 approve. 33k/23k.
- unix: round 1 approve-with-changes (pilot, wording, test body 4, skill quote applied; a sha per body rejected, the rows carry each sha); round 2 approve-with-changes. 41k/25k.
- codex (high effort): approve-with-changes, two medium.

Carried into implementation:
- rust: also assert `no rows written` for a body past 2.
- unix: remove any directory created for the pilot stub.
- codex: "highest body" is within one plan id; across ids the summary follows the last written row's plan.
- codex: assert whole status lines, with per-label counts equal to the rows newly appended.
