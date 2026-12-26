+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
due = "2026-12-26"
+++
# Count a week of records and rules-moved carries

## Question

Do ADR-0118's carries fire, and do they stay rare? Count a week of journal
outcomes `reviewed-by-patch-records-moved` and `reviewed-by-patch-rules-moved`
against full profile re-runs, and decide whether to keep them.

## Look at

- The greenbelay journal from the release carrying PR #570 (v6.36.0, the
  first tag containing 500536f6).
- `docs/plans/2026-12-19-review-survives-edits-never-read.md`.

## Answer looks like

- The three counts over one week, with the window, and keep or drop.

## Done when

The counts and the decision are in this ticket's Resolution.

## Resolution

decided-by: agent (ADR-0080); reopen: set status = "open" in docs/programmes/follow-ups/sable-puzzle-count-a-week-of-records-and-rules-moved-carries.md.

gist: keep both carries: records-moved held 15 pushes (33 profile passes), rules-moved held none, against 130 full profile re-runs in 3.3 live days; in relais a pack refresh also rewrites `HEADS.md`, which blocks the rules-moved carry.

**Window.** From the v6.36.0 tag (2026-12-19 15:56 CET) to 2026-12-26 02:00
CET, 6.4 days, on the one host that holds this journal. The host ran 6.35.0
until 2026-12-22: the first pass filed under `by-records-patch/` is from 18:23
CET that day. So the carries were live for the last 3.3 days only, not a week.

| count | since the release | while live (from 12-22 18:23) |
|---|---|---|
| `reviewed-by-patch-records-moved` (pushes) | 15 | 15 |
| profile passes held by the records key in those pushes | 33 | 33 |
| `reviewed-by-patch-rules-moved` | 0 | 0 |
| full profile re-runs | 182 | 130 |
| all fresh profile passes, first runs included | 599 | 408 |

A full profile re-run is a fresh `approve` or `approve-with-changes` for a
repository, plan and role that already had one. Rounds that ended in `rework`
file no pass, so they are not counted.

**Sources.** The raw journal reached back only to 2026-12-24 08:47, so the
counts come from the pass files (`how` and file time under
`~/.claude/greenbelay/implementation-review/`). For records-moved the journal
agrees: 12 in `rollup.log` and 3 in the raw generations make the same 15. For
rules-moved it cannot be checked past the raw generations: the roll-up keeps no
note outcome, so the 0 rests on no pass file having a `how` that ends in
`rules-moved`.

**Do they fire?**

- Records-moved: yes, in five repositories (relais 7, greenrack 3, greenbelay
  2, homelab 2, duro-app 1), on 10 distinct reviewed trees.
- Rules-moved: no. Of the 130 re-runs, 106 had a changed patch and 13 could
  not be rebuilt from git. The other 11 kept their patch while a rule file
  outside `.adr/packs/` moved, which ADR-0118 makes a miss.
- Two of those 11 (one relais push, `bc867efb` to `43d09a57`, backend and
  lang:rust) should have carried. Only the pack and the generated
  `.adr/records/HEADS.md` had moved, and `greentopo rules --json` gives the
  same 281 rules for both commits. `rules_other` covers `HEADS.md`, so the
  carry missed. All 3 pack commits on relais' main since the release touch
  another rule file as well; none of the 22 in the other repositories does.

**Do they stay rare?** Yes: 15 records-moved pushes against 137 plain
`reviewed-by-patch` ones, and 33 profile passes against 408 fresh ones, while
live.

**Decision: keep both.** Records-moved saves reviews in ordinary use.
Rules-moved has cost nothing and carried nothing wrongly, and its zero comes
from 3.3 days with one real case, which `HEADS.md` blocked. That is no ground
to drop it. More days alone would not change the records decision; rules-moved
needs a recount once the `HEADS.md` miss is fixed.
