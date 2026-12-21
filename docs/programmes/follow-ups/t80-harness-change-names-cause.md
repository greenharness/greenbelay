+++
type = "task"
mode = "afk"
status = "open"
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

Not started.

## Handoff

held: waits on blue-factory t98 (does the harness-change cause measure belong to G2)
