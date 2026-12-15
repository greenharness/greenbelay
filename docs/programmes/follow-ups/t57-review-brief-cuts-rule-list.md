+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# review-brief may cut a rule's list short when it embeds it

## Question

cluster-vision's interface review (2026-11-19) reported that the rule
`design-system.every-measure-is-a-token` reaches a UI review brief cut mid
sentence; decisions f65 (decisions#606) relayed it. The rule's theme-file exemption item is whole in the source: it ends
"…the values it may hold are validated by greenrack (ADR-0003 in greenrack), and
nothing else may use a literal." So a cut at "validated by" would come from
`greenbelay review-brief` when it embeds the rule, not from the rule. f65 did
not reproduce it: a brief for a UI repository with no diff carries no rules
block. Does `review-brief` truncate a rule's list items when it embeds them, and
if so, at what length or where?

## Look at

- `greenbelay review-brief` for a UI repository, with a diff, on a plan that
  cites `design-system.every-measure-is-a-token` (the rules block is present).
- The code that writes the rules block into the brief: where a rule body is
  cut, and whether list items are cut on a fixed length or a line count.

## Answer looks like

Either a reproduced cut with its cause and a fix that keeps each list item whole
(with a test that pins the exemption list's last item), or a recorded finding that
the brief embeds rules whole and the cut seen in review came from elsewhere.

## Resolution

gist: `review-brief` never embeds `design-system.every-measure-is-a-token`, and embeds the rules it does carry whole; the cut came from the hand-built UI review brief.

- `greentopo rules --all --json` (cluster-vision, 2026-12-15) gives the rule `governs: null`, `applies: ["ui"]`. `review-brief` asks for `--level constraint --governs code --full` (`RULES_ARGS`, `review_brief.rs`), so the rule is not in its rules block in any repository checked (customer-vision, cluster-vision, duro-app, activity-vision, application-landscape, greenrack): that is f65's "no rules block" seen from the other side.
- For the rules it does carry, `render_rules` writes `statement` and `body` as is; no length or line cap, and `greentopo`'s stdout is read uncapped (`run_bounded`). Nothing in the crate cuts a list item.
- `greentopo rule design-system.every-measure-is-a-token` prints the theme-file item whole, ending "…and nothing else may use a literal."
- The `interface-review` agent's prompt takes the exemption list from a brief "the session built" by hand (`~/.claude/agents/interface-review.md`): that paste, or the reviewing agent's quoting of it, is where the cut can only have happened. No greenbelay code change; no test added, since no behaviour was found wrong.
- Follow-up outside this ticket: if the cut recurs, capture the exact brief the session pasted into the `interface-review` prompt; greenbelay does not produce it.
