+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
due = "2026-12-14"
+++
# Programme pass: the week-one recount

## Question

greenbelay 6.26.0 (ADR-0098) lets a programme ticket's UI push through the
push-preview gate with no Approve question when its map is approved or
standing. Did that remove the asks, and did the evidence still reach the PRs?

1. Run `rg 'push-preview - (approved|programme)' ~/.claude/greenbelay/journal.log*`
   over 2026-12-08 to 2026-12-14. Expect 0 `approved` lines from `-wt-t…`
   worktrees.
2. Open every `programme` pass's PR. Check that it has the guide and the
   screenshots. Count the share of passes from `standing` maps and from
   picked mockups.
3. Count AskUserQuestion prompts in ticket-session transcripts whose text
   contains `merge`, `approve` or `push`. Expect 0.
4. Rollback trigger: more than 2 UI fix or revert PRs within 7 days of a
   `programme` pass, or any pass whose PR lacks the guide or screenshots.
   When it fires, revert the 6.26.0 gate change and file the superseding ADR
   (ADR-0098 is never edited in place).

## Look at

- `crates/greenbelay-process/src/programme.rs`, `preview.rs`
- decisions `docs/adr/0098-a-programmes-approval-covers-its-tickets-previews.md`
- decisions `docs/plans/2026-12-07-programmes-approval-covers-ticket-previews.md`, Verification

## Answer looks like

The counts above in the ticket's Resolution, and either "kept" or the revert
PR plus the superseding ADR.

## Handoff

held: the week-one recount is inconclusive and the rollback verdict is the
person's. Six passes ran 2026-12-08 to 2026-12-14 (happier f15, f09, f07;
website-builder f88; kb-vision t01, t02). Steps 1 and 3 hold (0 `approved`
lines from `-wt-t…` worktrees, 0 merge/approve/push prompts). Step 2: the only
PR (happier #41, f15) has no guide or screenshots; f09 and f07 landed on `dev`
with no PR; the other three are unpushed. Read literally, the trigger fires on
f15, but several fixes only add accessible names and nothing visible to
screenshot, so the miss may be the worktree-task guide step, not the gate.
Decide: rerun the recount once the three unpushed passes have PRs, or treat the
trigger as fired and revert 6.26.0 with a superseding ADR. Do not retry before
that.
