---
status: done
branch: prog/follow-ups/f171-plan-review-count-third-round
repos: [greenbelay]
ticket: decisions:follow-ups/f171-plan-review-count-third-round
plan-id: p-01M9PRZ1XW5N3J4Q48RRBAGHG2
---
# plan-review record counts a third round

## Review panel

👉 **Decide:** none — approve if a pinned test is the answer, since f133 already fixed the scanner.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** `resume` round number and counter id; a negative case; stderr summary pinned; replay fully isolated with an expected count.
**Verdicts:** round 1: 4 approve-with-changes; round 2: 2 approve, 2 approve-with-changes; 8 carried; words 393 → 456 (×1.16); remove 0, merge 0. codex: not run (ticket session).
📄 Full reviews: [2026-12-13-plan-review-third-round.reviews.md](2026-12-13-plan-review-third-round.reviews.md)

## Picture

```
launch a1      -> round 1 (body A)   answer: agentId=a1
SendMessage a1 -> round 2 (body B)   answer: resumedAgentId + revivedAgentId
SendMessage a1 -> round 3 (body C)   answer: revivedAgentId only
                        |
                        v
plan-review record -> rows for a1: round 1, round 2, round 3
```

One panel agent reviews three bodies; the third answer carries only `revivedAgentId`, and the ledger must still get its round-3 row.

## Goal

Pin that `greenbelay plan-review record` writes a row for the third round of a plan-review agent resumed twice with `SendMessage`, in the answer shapes Claude Code really wrote.

## Diagnosis

The ticket's session (35c150d1, 2026-11-28, side transcript `agent-a444255d2d994b5a9.jsonl`) resumed four panel agents twice. The first resume's answers carry `resumedAgentId` and `revivedAgentId`; the second's carry `revivedAgentId` alone. The scanner then required `resumedAgentId`, so round 3 was dropped. Follow-ups f133 (greenbelay CHANGELOG, `revivedAgentId` stands in when `resumedAgentId` is absent or null) already changed the scanner in `crates/greenbelay-process/src/plan_review.rs`. No test resumes one agent twice, and no `record` test uses the `revivedAgentId`-only answer, so the third round is not pinned.

## Non-goals

The scanner, the `plan-review` skill text and the ledger schema are unchanged. Rows the ledger already lacks for past sessions are not backfilled.

## Code review

- greenbelay: backend, lang:rust (tui, unix left out: test-only, no command output or flag changes)

## Behaviour

No behaviour change. In `tests/review_outcomes.rs`, `resume` takes the answer it returns and the round number: its tool-use id comes from the `World` counter, as `launch`'s does, and its message says `Round N.`. Existing callers keep the `resumedAgentId` answer and their assertions unchanged. A new test launches `ag-b` on body A, changes the body with `set_body`, resumes it on body B answering `{"resumedAgentId", "revivedAgentId"}`, then on body C answering `{"revivedAgentId"}` only. It asserts three `ag-b` rows, rounds 1, 2 and 3, three distinct `body_sha`, and the stderr summary naming round 3. A second case answers the second resume with `revivedAgentId` naming another agent and asserts no round-3 row.

## Phases

- [x] Phase 1: extend `resume` and add the twice-resumed test in `tests/review_outcomes.rs`

## Verification

- `cargo test --test review_outcomes` passes, the new test included.
- Red proof: with the scanner's `revivedAgentId` fallback reverted locally (not committed), the new test fails on the missing round 3.
- Replay (manual, best effort; the transcript is this machine's): `record` built from this branch, under `env HOME=$S CLAUDE_CONFIG_DIR=$S/claude XDG_STATE_HOME= XDG_CONFIG_HOME=$S/cfg`, with `--transcript` at the 35c150d1 side transcript `agent-a444255d2d994b5a9.jsonl` and the f132 plan, exits 0. Expected: each of the four agents resumed twice has a round-3 row in `$S`'s ledger (`jq` on `outcomes.jsonl`); the real ledger's checksum is unchanged.
- `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` clean.

## Observed (before the push)

- `cargo test --test review_outcomes` → both new tests pass → pass (relais verify run `run-6627d26565d2e-1350c`: fmt, clippy `-D warnings` and the full suite green).
- Red proof: `revivedAgentId` fallback reverted locally → the twice-resumed test fails → failed with 2 rows, expected 3; scanner restored, not committed.
- Replay on the 35c150d1 side transcript and the f132 plan (`greenbelay-wt-f132/docs/plans/2026-11-29-plan-review-finds-side-transcripts.md`), isolated under a `mktemp -d` `HOME`, `CLAUDE_CONFIG_DIR`, `XDG_STATE_HOME`, `XDG_CONFIG_HOME` → a round-3 row per agent → `wrote 12 rows (round 1: 4; round 2: 4; body 3 after round 2: 4; …)`, exit 0; the reverted binary wrote 8. The real `~/.claude/greenbelay/plan-review/outcomes.jsonl` shasum is unchanged.
- The `.adr/packs/decisions.pack` refresh from worktree-task's Start step was dropped at the rebase: main had already refreshed it (`greentopo add --check` exit 0).

## Implementation review

- implementation-review (opus): approve-with-changes; Phase tick and observed results fixed here; pack refresh dropped at the rebase (main carries it). 42k, 35 s.
- backend (sonnet): approve-with-changes; red proof recorded above; NotResumed drop not printed by `record` `deliberate: rows are the contract`. 33k, 16 s.
- lang:rust (sonnet): approve-with-changes; `Answer` enum for `resume` and the two stderr negatives `deliberate: test-only helper, the negatives mirror the positive pin`. 39k, 12 s.
- Delta after the rebase onto `e2019f01` (test commit unchanged, pack commit dropped): implementation-review approve (50k, 21 s), backend approve (41k, 11 s), lang:rust approve (37k, 10 s).

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=0e2fa8859173 -->
