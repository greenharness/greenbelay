---
canonical: decisions:docs/plans/2026-12-09-skip-local-tests-relais-greengate-greenbelay.md
phases: [2]
status: done
---
Part of [Skip local tests in relais, greengate, greenbelay](https://github.com/fredericrous/decisions/blob/main/docs/plans/2026-12-09-skip-local-tests-relais-greengate-greenbelay.md).

## Code review

- greenbelay: none — config and markdown only

## Implementation review

- round 1: approve-with-changes (72k, 66 s); blocking: the stamp claim was false, fixed (declaration kept, full id in relais.toml, person's choice); `--locked` deliberate: CI is a Non-goal, filed.
- rounds 2-4 (27k/65k/25k): approve-with-changes; stale Handoff dropped here; plan amendment lands in decisions first; holds-until names no ticket, deliberate: the inbox line is filed at the next boundary.
