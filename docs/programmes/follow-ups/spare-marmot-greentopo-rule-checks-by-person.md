+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Re-run two greentopo checks behind the review-brief answer

## Question

t57 (#526) found that `review-brief` embeds the rule
`design-system.every-measure-is-a-token` only as its one-line statement, never
its body. Two facts behind that were checked only in cluster-vision, by the
session, and the implementation review asked for them to be re-run. Do both
hold on a second machine or checkout? Both are read-only commands, so an agent
runs them (`work.person-decisions`).

## Look at

Checklist, run in a repository whose `greentopo rules --all` lists
`design-system.every-measure-is-a-token`, such as cluster-vision (the t57
session used it). A listing without the rule is the wrong repository, not a
mismatch:

1. `greentopo rules --level constraint`: the line for
   `design-system.every-measure-is-a-token` reads `constraint <id> <statement>`
   with the statement alone. Its exemption items must not appear.
2. `greentopo rules --all --json`: that rule has `governs: null` and
   `applies: ["ui"]`.

## Answer looks like

- Both checks match the t57 Resolution: the constraint listing carries the
  statement only, and the rule has `governs: null`.
- A mismatch is recorded here as a finding, with the output pasted, and the
  t57 Resolution is corrected by a new ticket, not by editing the closed one.
