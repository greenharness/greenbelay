+++
type = "task"
mode = "afk"
status = "open"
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
