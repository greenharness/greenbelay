+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Count `fixed` rows outside `status`

## Question

#503 journals `fixed`, `would-fix`, `fix-dropped` and `fix-failed`, and the
roll-up keeps those rows, but only `greenbelay status` counts them.
`Bucket::of` returns `None` for them, so the weekly report
(`Buckets::add`), the `harness.fire` beacon, and possibly graduate and
compliance, would see a rule moved to `fix` go quiet. The plan's 14-day
success and rollback measures need a reader before any default moves to
`fix`. Which readers must count them, and how?

## Look at

- `docs/plans/2026-12-13-hooks-fix-the-command.md`: the success measure and
  the PR (c) review section.
- `crates/greenbelay-guard/src/rollup.rs`: `Bucket::of`, `Buckets::add`.
- `crates/greenbelay-guard/src/journal.rs`: `outcome`, `FixNote`.
- The graduate and compliance readers, and the beacon schema.

## Answer looks like

- A list of the readers that drop these rows, and a PR that counts them
  where the measures need it (a beacon schema change named), before the
  first default moves to `fix`.
