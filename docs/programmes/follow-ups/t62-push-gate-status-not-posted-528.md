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

## Handoff

held: the research is finished and pushed on PR #532 (branch
`prog/follow-ups/t62-push-gate-status-not-posted-528`), but it cannot close
here. Greenbelay is in `rnd` mode, so `merge-when-green` counts #532 green only
on a `greensummit/push-gate` status, and that status cannot post until
greenbelay has a verify-only job (or the mode returns to `maintenance`). No
such job or poster exists, and no fix ticket exists yet; this ticket does not
own that fix. Decide: (1) add a greensummit status poster plus a greenbelay
verify-only job on pull requests, or (2) return greenbelay to `maintenance`
until it exists. Until one is decided, the person may merge #532 on its checks,
and the ticket closes when #532 lands. Do not relaunch: a rerun reaches the
same wait.
