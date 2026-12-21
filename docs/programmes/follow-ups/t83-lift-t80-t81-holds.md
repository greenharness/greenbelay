+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Lift the held lines on the two harness-change cause follow-ups

## Question

blue-factory t98 closed on 2026-12-21 (PR #126) with option A: the harness-change cause measure stays outside G2. The hold that `t80-harness-change-names-cause.md` and `t81-output-audit-fingerprint.md` carry in their Handoff waited on that decision, so it has lifted. Remove the `held: waits on blue-factory t98 ...` line from each of the two files, named by file because their ids collide with other tickets, so the drive can pick them up.

## Look at

- `docs/programmes/follow-ups/t80-harness-change-names-cause.md`: the `held:` line under `## Handoff`.
- `docs/programmes/follow-ups/t81-output-audit-fingerprint.md`: the `held:` line under `## Handoff`.

## Answer looks like

Neither file has a `held:` line any more, and nothing else in either file changes. `relais programme` no longer reports either file as held. Docs only; no code changes.

## Resolution

gist: removed the `held: waits on blue-factory t98` line from the Handoff of t80-harness-change-names-cause.md and t81-output-audit-fingerprint.md; nothing else changed.
