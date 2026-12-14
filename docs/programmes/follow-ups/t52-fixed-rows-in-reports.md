+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: the weekly roll-up (`greenbelay rollup`) and the `harness.fire` beacon were the two readers that dropped the fix rows; both count them now, the beacon schema unchanged.

- Readers audited: `rollup` (`Buckets::add`, `build`, `RuleReport`) and `beacon::fire` dropped `fixed`, `would-fix`, `fix-dropped`, `fix-failed`. `Seen::count` (`status`) and the roll-up fold already kept them; `graduate` and `compliance` read no journal outcomes; `counts_for_session` stays denied/advised.
- Roll-up: `firings` and `rate/1000` include `fixed` and `fix-dropped`; `--json` carries `fixed`, `would_fix`, `fix_dropped`, `fix_failed` (always emitted); the text table ends with a pointer line when a week has any.
- Beacon: `fixed` and `fix-dropped` emit `harness.fire` with verdict `warn`; `would-fix` and `fix-failed` emit nothing. No schema change: the `pass|warn|block` enum is the receiver's contract. `warn` therefore mixes advised and fixed calls, so the 14-day success and rollback measures read the roll-up's fields, not the beacon. A `fix` verdict would be a receiver change (blue-factory), not made.
- Plan: `docs/plans/2026-12-14-fixed-rows-in-reports.md`.
- Follow-up carried: after release, one `fixed` call at stance `fix` should give one `warn` `harness.fire` at the receiver; the `retro` reader of `greenbelay-rollup-v1` sees `firings` step for a rule at `fix`.
