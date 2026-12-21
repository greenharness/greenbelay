+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Check that a harness PR names its cause and target

## Question

From blue-factory t23 (closed 2026-12-21, PR #124). ADR-0079
(`harness.change-targets-a-counted-cause`) asks a harness change to name a
`Cause:` and a `Target:` in its PR body or plan, or an exemption. Adherence
was 0 of 84 `fix` PRs merged 2026-11-21 to 2026-12-21, and 1 of 321 harness
PRs carries both lines. Under 50% opens a greenbelay check.

Add a check that reads a harness PR's body or the plan it lands, and refuses
a mistake-reducing change (a hook, skill, agent, gate or always-on text) that
names neither `Cause:` and `Target:` nor an exemption. The plans carry the
Target more often than the bodies do, so the check reads the plan too.

## Answer looks like

The check's rule, a test over the 84 fix PRs as fixtures, and its outcome on
the set: how many it would have refused, and which exemptions it honours.

## Resolution

gist: `greenbelay change-cause` refuses a `fix` to a harness part that names no `Cause:`/`Target:` (body or changed plan) and no `Exempt: <reason>`; over the 112 greenbelay and greengate fix PRs of 2026-11-21 to 2026-12-21 it refuses 31 (2 false positives, 6%), 81 touch no harness part.

The check: `crates/greenbelay-process/src/change_cause.rs`, `docs/change-cause.md`, plan `docs/plans/2026-12-21-harness-change-names-cause.md`, test `tests/change_cause.rs` over `tests/fixtures/change-cause/fix-prs.json`. A harness part is a `rules/`, `hooks/`, `skills/`, `agents/` or `assertions/` directory, `plugin/`, `.claude/`, a `SKILL.md`, `greengate.conf` or `AGENTS.md`/`CLAUDE.md`/`GEMINI.md`. Exemptions: `Exempt: <reason>` (any title), or a conventional type of feat, refactor, docs, chore, test, build, ci, style, perf or revert. The blue-factory 84 were not reachable; the 112 PRs of these two repositories replace them, and none carries the lines. Not wired into any gate: the wiring bar is under a fifth false positives on a sampled read.

## Handoff

