+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Share one harness-path matcher across three checks

## Question

t86 (PR #594) gave `change_cause` its own test of what a harness part is (a `rules/`, `hooks/`, `skills/`, `agents/` or `assertions/` directory, `plugin/`, `.claude/`, a `SKILL.md`, `greengate.conf`, `AGENTS.md`/`CLAUDE.md`/`GEMINI.md`). `implementation_review` and the `agent_guidance_written` rule each carry a similar matcher, so the three can drift apart. An optional refactor, left by t86.

## Look at

- `crates/greenbelay-process/src/change_cause.rs`
- `crates/greenbelay-process/src/implementation_review.rs` (its instructions-file match)
- `crates/greenbelay-guard/src/rules/agent_guidance_written.rs`

## Answer looks like

One matcher, in one place both crates can use, called by the three checks; any difference between the three sets kept on purpose is named at the call site. `cargo test --workspace` passes with no change in the corpus or fixture verdicts. Or, if the sets differ by intent, a note in this ticket saying why they stay apart and the ticket closed.
