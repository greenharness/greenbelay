+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

decided-by: agent (ADR-0080); reopen: set status = "open" in docs/programmes/follow-ups/t92-share-harness-path-matcher.md.

gist: the three path matchers stay apart: they answer different questions over different sets, and no code changed.

Read on `origin/main` at e9bb2f7e (2026-12-22):

| Matcher | Question | Names it takes | Where it looks |
|---|---|---|---|
| `change_cause::is_harness_path` | is a changed path a harness part (ADR-0079)? | `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `SKILL.md`, `greengate.conf`, `plugin/`, `.claude/`, the five part directories | anchored at the repository root (`greengate.conf`, `plugin/`, `.claude/`, the directories); never under `docs/`, `tests/`, `target/` or `fixtures` |
| `implementation_review::instructions` | must this file under `docs/programmes/` never be carried unread as a record? | `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, anything under `.claude/` | at any depth; only asked about paths under `docs/programmes/` |
| `agent_guidance_written::is_guidance` | do the `guidance.*` and `prose.*` rules apply to this write? | `AGENTS.md`, `CLAUDE.md`, `CLAUDE.md.tmpl`, `MEMORY.md`, `SKILL.md`, `agents/*.md` under `.claude/` or `dot_claude/` | at any depth |

- Only `AGENTS.md` and `CLAUDE.md` are in all three.
- `is_harness_path` excludes all of `docs/`, which is the only place
  `instructions` is asked about: calling it there would answer "no" every
  time, and a nested `CLAUDE.md` would be carried unread.
- One function for the three would need a switch for anchoring, one for the
  exclusions and one per name set, so each caller would still hold its own
  set, behind a flag instead of in its own module.
- `GEMINI.md` is missing from `is_guidance` (and from
  `agent_guidance_shape::kind`, which holds the same names) with no recorded
  reason. Adding it changes what the hook advises, which this ticket's
  "no change in verdicts" rules out; it is listed as a follow-up.
