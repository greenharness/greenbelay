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

gist: `review-brief` never carries the rule's exemption list (its body); it lists only the rule's one-line statement, so the cut at "validated by" did not come from it.

- The rules block (`RULES_ARGS`, `--governs code --full`) does not hold the rule: `greentopo rules --all --json` (cluster-vision, 2026-12-15) gives it `governs: null`, `applies: ["ui"]`. `render_rules` writes `statement` and `body` unchanged for the rules it does hold, and `greentopo`'s stdout is read uncapped (`run_bounded`).
- The rule does reach the brief a second way: `greentopo rules --level constraint` (no `--governs`) lists it, and `review_brief.rs` embeds that listing as `# Constraint rules` (no profile) or through `constraint_index` (a `--profile` brief). That listing is one line per rule, `constraint <id> <statement>`: the statement alone, never the body, so the exemption items are in neither path.
- `constraint_index` does cut: a statement over 72 characters is cut at a word and ends `…`. For this rule the statement is "In `@greenharness/greenrack-ui` and in every greenrack consumer's styles, a measure is a published greenrack token (`--gr-*`): …", so a profile brief shows it cut after "consumer's" (the 72-character take ends on "styles" and the word cut drops it). It is a cut of the statement by design (the index is ids and titles, ADR-0065), at a different place from "validated by"; the reported text cannot come from it.
- `greentopo rule design-system.every-measure-is-a-token` prints the theme-file item whole, ending "…and nothing else may use a literal."
- So the exemption text the interface review saw was pasted by hand: `~/.claude/agents/interface-review.md` says its prompt carries the exemption list from a brief "the session built". No greenbelay code change; no test, since nothing was found wrong.
- Follow-up outside this ticket: if the cut recurs, capture the exact text pasted into the `interface-review` prompt; greenbelay does not produce it.
