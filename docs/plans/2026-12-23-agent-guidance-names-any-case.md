---
status: done
branch: prog/follow-ups/epic-basin-match-agent-guidance-names-case-insensitively
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/epic-basin-match-agent-guidance-names-case-insensitively
plan-id: p-01MAH4XG1SJXHZ6ENB0SXVDWK2
---
# Match agent guidance names case-insensitively

## Review panel

👉 **Decide:** none — approve if asking a review again is the safe side.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet); ⚠ codex: usage limit.
**Changed by review:** `AGENTS.override.md` matched; near-name rows; what the doc must say.
**Verdicts:** 2 approve, 2 approve-with-changes; 1 carried; words 279 → 332 (×1.19); remove 0, merge 0.
📄 Full reviews: [reviews](2026-12-23-agent-guidance-names-any-case.reviews.md)

## Picture

```
branch adds docs/programmes/claude.md, or CLAUDE.local.md there
                    today                         after
instructions(path)  false                         true
records key         filed: carried unread         none: review asked
```

Such a file stops being a record, so a review no longer carries over it.

## Goal

A file an agent loads as instructions never travels as a record (ADR-0118),
whatever the case of its name, and `CLAUDE.local.md` included: macOS opens
`claude.md` where `CLAUDE.md` is asked for.

## Non-goals

- `RULE_FILES` and `RULE_DIRS` (the rules fingerprint, root only) keep their
  exact-case match.
- The guard rules that match guidance names (`agent-guidance-written`,
  `agent-guidance-shape`, `change-cause`) are unchanged.
- ASCII case only: no Unicode case folding.

## Code review

- greenbelay: backend, lang:rust (unix, tui left out: no command, output or exit code changes)

## Behaviour

`instructions(path)` in `implementation_review.rs` lowercases the path (ASCII)
and is true when:

- the file name starts with `claude` and ends with `.md` (`claude.md`,
  `CLAUDE.local.md`, and any other `claude*.md`);
- or the file name is `agents.md`, `agents.override.md` or `gemini.md`;
- or any part of the path is `.claude`.

A true answer under `docs/programmes/` already means no records key. A record
whose own name starts with `claude` also gets none: the review is then asked
again, which is the safe side.

The sentence in `docs/implementation-review.md` and the changelog entry both
say that the names match in any case, that every `claude*.md` counts (so a
record such as `claude-notes.md` too), and that a branch listing one under
`docs/programmes/` is asked for review again.

## Phases

- [x] Phase 1 — the match, its test rows, the sentence in the doc and the release note: `crates/greenbelay-process/src/implementation_review.rs`, `docs/implementation-review.md`, `CHANGELOG.md`

## Verification

- `cargo test -p greenbelay-process --lib -- instruction`: new rows
  `docs/programmes/claude.md`, `docs/programmes/CLAUDE.local.md`,
  `docs/programmes/follow-ups/Agents.md`, `docs/programmes/AGENTS.override.md`
  and `docs/programmes/.Claude/rules.md` give no records key. The rows fail on the old match and pass on the new one.
  Near names `docs/programmes/about-claude.md` and
  `docs/programmes/subagents.md` keep the code-only records key.
- `cargo test -p greenbelay-process records`: the other records-key tests
  still pass.

## Observed

| input | expected | actual |
| --- | --- | --- |
| new rows, old `instructions` | fails | `an_instruction_file` fails on `docs/programmes/claude.md` |
| `cargo test -p greenbelay-process --lib -- instruction records`, new match | pass | 7 passed |
| `cargo fmt --check` | clean | exit 0 |
| clippy, stamped by the relais run | pass | `pre-commit-clippy` stamped |

## Decision log

- decided-by: agent: `claude*.md` stays as the ticket says (backend proposed two exact names).
- Carried into implementation and applied: the doc and changelog name `AGENTS.override.md`.
- The relais run run-6634a23f64bad-8b2e was interrupted from outside during its cargo test; its candidate was checked by hand.

## Implementation review

- implementation-review (opus): approve; one low finding, the first test filter in Verification, corrected here (86k tokens, 35 s).
- backend (sonnet): approve, no finding (51k tokens, 20 s).
- lang:rust (sonnet): approve, no finding (29k tokens, 19 s).

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=3335c11219b0 -->
