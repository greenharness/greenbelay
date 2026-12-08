+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: the ledger `round` is the reviewed body's position, so a backend re-run
after round 2 got 3; `record` now prints `body 3 after round 2` and lists a
call's rows per label.

- t28: the third body was backend's re-run after the Codex edit. Its row
  holds `round: 3` and still does: the ledger is unchanged.
- t20: the round-2 rows were not mislabelled. The ledger holds six rows with
  `round: 2` and one backend row, on a third body, with `round: 3`; one call
  wrote all seven and its status line named only the last row's number. The
  map's Handoff doubt about that ledger is answered: its numbers are sound.
- Plan: `docs/plans/2026-12-08-plan-review-record-round-label.md`.
