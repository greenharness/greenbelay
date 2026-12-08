+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# plan-review record labels a re-run "round 3"

## Question

Seen twice: `greenbelay plan-review record` wrote rows as "round 3" though
the `plan-review` skill has no round 3. In t28 (2026-12-08) it was the
backend re-run after the Codex round; in t20's ledger the round-2 rows were
written as "round 3". What should each re-run be labelled, and why is it not?

## Look at

- the `plan-review record` code in `crates/`
- `docs/plans/2026-12-08-answer-latency-test-no-sleep.reviews.md`
- `~/.claude/skills/plan-review/SKILL.md`, the rounds it defines
- the map's 2026-12-08 Handoff note on t20 (read only: t20 stays held and
  its worktree is not this ticket's)

## Answer looks like

A PR with a test that fails without the fix, or the measured reason "round 3"
is the right label.
