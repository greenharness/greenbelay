# Full reviews (reference): phase headings are phases

Round 1 (body f3471facdfc3, sonnet), all approve-with-changes, every finding accepted and applied:
- backend (61k, 101 s): #1 high, a heading repeating a phase number counts twice; #2 high, no data model for a mid-phase decision; #3 medium, the old/new comparison skips heading plans.
- lang:rust (45k, 37 s): #1 high, `PhaseSpan` holds one range; #2 high, bullets under `### 🧑` unspecified; #3 medium, no `slice` or `counts` test.
- tui (45k, 48 s): #1 medium, `phases:0` advice hides the form problem; #2 medium, compare on copies; #3 medium, a heading plan's slice sha can move on upgrade; #4 low, the doc line had no content.
- unix (32k, 28 s): #1 medium, compare full stdout, stderr and exit status; #2 medium, decision representation.

Round 2 (body aeac9dbbb1ae, sonnet), all approve-with-changes, round-1 findings all resolved, new ones carried into implementation:
- backend (39k, 78 s): #1 medium, only an own `Phase <n>` counts as a repeat, never a place label (`phase 1`); #2 low, state the comparison as a bound: `phases:` ≤ distinct `<n>` plus unnumbered items.
- lang:rust (37k, 47 s): #1 low, the new advice replaces the whole `NAME_THE_FILES` text; #2 low, run the root `tests/plan_review.rs` too.
- tui (24k, 19 s): #1 low, same as lang:rust #1; the "panel was seated from…" tail stays.
- unix (34k, 45 s): #1 medium, each comparison run uses a fresh copy at the same path and an empty temporary `CLAUDE_CONFIG_DIR`, and masks the random plan-id.

Codex (gpt-6-astra, high): approve-with-changes. #1 medium, `counts` must leave a nested decision's lines out of the enclosing phase's release wording. Carried into implementation.
