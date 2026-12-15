+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Find why the push-gate status never posted on #528

## Question

PR #528 (merge c7af7250) merged on its 10 passing checks. In R&D mode green is
normally the `greensummit/push-gate` status, and that status never posted on
the PR. Why did it not post, and does the merge rule need it?

## Look at

- PR #528's status checks (`gh pr view 528 --json statusCheckRollup`).
- The push-gate status poster and its trigger in the CI config of greensummit
  and greenbelay.

## Answer looks like

- A named cause (a missing trigger, a skipped job, or a poster fault), and
  either a fix ticket or a recorded decision that the 10-check merge is the
  accepted rule.
