+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
due = "2026-12-05"
+++
# push-browser-check, day 14: does the pass share reach 70%

## Question

On 2026-11-28 ([t01](t01-push-browser-check-day-7.md)), UI pushes passed 57%
of the time (32% in the last 2.5 days). Most advices were repeats on a tree
the agent pushed again before checking; two of the three repeated trees
never got a check. Does the share reach the bar by
2026-12-05? If not, why does an advised session push again instead of
running the check?

## Look at

- Count it the same way as t01: same outcome buckets, same ratio, same
  answer order (≥70% → hold texts, then graduate; >30% `unreachable` →
  demote; otherwise stay and record why).
- Count from the extract, not the journal. The journal rotates in about 2.5
  days, and the rollup drops `check=`. Since 2026-11-28, the launchd agent
  `com.fredericrous.t09-pbc-extract` has run
  `~/.local/state/t09-pbc-extract/extract.sh` at 02:10 and 14:10. It writes
  the rule's lines, `LC_ALL=C sort -u`, into
  `~/.local/state/t09-pbc-extract/push-browser-check.lines`. It skips the live
  journal's last line, which may be half-written. It was seeded from the t22
  snapshots, so it holds every line from 2026-11-23 02:30 UTC.
  - Check its `launchd.log` for a run each half-day, and that the first and
    last stamps cover the window.
  - Lines carry second-resolution stamps, so two identical lines in one
    second collapse into one. That undercounts by at most one push.
  - After counting: `launchctl bootout gui/$(id -u)/com.fredericrous.t09-pbc-extract`,
    then delete its plist. Keep the extract until the rule leaves advise.
  - If the rule stays at advise again, file making the rollup keep `check=`
    for advise rows, so that the next check needs no agent.
- For each tree advised more than once: read that session's transcript at
  the second push. Was the advice shown, and did the agent read it as
  optional? If so, the advice text is the thing to fix.

## Done when

The answer is recorded as in t01, with an unreachable share measured over
the whole window from 2026-11-23, and the extract agent removed.

## Resolution

gist: push-browser-check stays at advise on day 14 (56% passes, 0 of 72 advices unreachable); advice does not hold the push, and the one session read never acted on it.

Stay at advise. Counted 2026-12-05 from the extract
(`~/.local/state/t09-pbc-extract/push-browser-check.lines`), same buckets and
ratio as [t01](t01-push-browser-check-day-7.md). The extract holds 2578 lines,
2026-11-23 02:30 UTC to 2026-12-05 12:56 UTC; `launchd.log` shows a run each
half-day (and one extra on 12-05).

| window | passes (bound + remembered + declared) | advices | pass share |
|---|---|---|---|
| 11-23 → 11-28 | 60 | 47 | 56% |
| 11-28 → 12-02 | 11 | 12 | 48% |
| 12-02 → 12-05 | 21 | 13 | 62% |
| all | 92 (48 + 44 + 0) | 72 | **56%** |

- Under the 70% bar, so no graduation; `graduate` was not run.
- Unreachable: 0 of 72 advices over the whole window (56 `missing`, 16
  `stale`, 0 `unreachable`, 0 `gap`), so no demote.
- `remember-failed`: 0; `deny denied`: 0. Not counted: 1520 `no-ui-repository`,
  720 `unresolvable`, 143 `no-interface-change`, 24 `delete-only`, 3
  `land-refused`, 4 working-directory-gone.
- The 72 advices fell on 45 trees; 12 trees were advised more than once (8, 5,
  4, 3, 3, 3, 3, then five twice). Sessions advised twice or more that never
  passed afterwards: 2c5d66f9 (8 advices, 0 passes), 4c740c52 (3, 0), 35cb7f36
  (3, 0), 717ac99a (2, 0).
- Why an advised session pushes again: read in 2c5d66f9
  (greenrack-wt-first-touch, 8 advices on one tree, never checked). The advice
  text was shown and is imperative ("Launch `browser-check` ... then push
  again"), but at `advise` the push it rides on goes through. The agent had
  already started a `greengate land` and spent its next turns waiting on that
  land, not on the advice; it never mentions the advice. So the advice arrives
  after the action it concerns and costs the agent nothing to skip. The text is
  not the defect; the stance is: at `advise` the push is not held. Only this transcript was read; the
  other 11 repeated trees were not, so this is a finding, not a measure; sessions f8386105 and 851707db did pass
  after advices (7 and 6 passes).
- The rollup drops `check=`, so a later count needs the extract. Filed as
  [t19](t19-rollup-keeps-check-for-advise-rows.md). The extract stays until the
  rule leaves advise; the extract agent `com.fredericrous.t09-pbc-extract` was
  booted out and its plist deleted.

Next: the person decides whether `advise` should hold the push once per tree
(a stance between advise and deny), or the plan stays as is. No further dated check is
scheduled: the stance is the person's call, so no recount is due until they
choose.

decided-by: agent (ADR-0080); reopen: set status = "open" in docs/programmes/follow-ups/t09-push-browser-check-day-14.md
