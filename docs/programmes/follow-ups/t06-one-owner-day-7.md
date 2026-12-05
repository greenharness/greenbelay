+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
due = "2026-12-02"
+++
# Do owner lookups hold up after a week live

## Question

Seven days after greenbelay 6.13.0 (owner records, the resume check, push
attribution), do the `work-owner` journal lines show the registry read
holding, or should the rule go back to `observe` with auto-claims off?

## Look at

- The journal: `work-owner` lines by outcome (`live`, `cleared`, `gone`,
  `stale`, `unknown`, `own`, `none`, `taken-over`, `continued`, `disagree`,
  `pushed`, `lock-busy`, `error`).
- `~/.claude/sessions/*.json` against the `live` lines: a `live` for a pid
  with no registry file is a defect.
- Resume prompts that matched a record against those that stayed silent.

## Answer looks like

Counts per outcome over the week. Roll back (stance `observe`,
`greenbelay.work-owner.auto-claim false`) if any `live` was reported for a pid
with no registry file, if `unknown` exceeds 10% of lookups (a drifted
registry format), or if a steal followed a WARNING. Otherwise keep `advise`
and close.

## Resolution

gist: work-owner stays at `advise` with auto-claims on: no `live` without a registry file, 3 `unknown` (none a registry drift), no steal after a WARNING.

Measured 2026-12-05. The journal (`~/.claude/greenbelay/journal.log*`)
now reaches back only to 2026-12-02 09:05, so the window is days 7.3 to
10.3 after greenbelay 6.13.0 (tagged 2026-11-25). Days 0 to 7 rotated out,
and `rollup.log` keeps no `work-owner` rows, so the week the ticket names
cannot be counted. The triggers are trip-wires, and none fired in the
window; the steal trigger was checked over the full week from transcripts.

Counts per outcome, 561 `work-owner` lines to 2026-12-05 19:18 UTC:

| outcome | lines |
|---|---|
| claimed | 276 |
| pushed | 142 |
| live | 139 |
| unknown | 3 |
| taken-over | 1 |
| cleared, gone, stale, own, none, continued, disagree, lock-busy, error | 0 |

- **`live` against the registry.** 139 lines. 136 name an owner record
  that is still the one in place. For 128 of them, the pid has a registry
  file now whose `startedAt` equals the record's `started_at`, so it is
  the same process. That is pids 3135, 67840, 65040 and 1308. Pid 3135 is
  a driver, and it accounts for 104 of those lines. For the other 8 (pids
  44186 and 97625), the session has exited, but its transcript runs across
  each line's time. The other 3 records were replaced since. No `live`
  names a pid with no registry file. By construction it could not:
  `liveness_in` returns `Live` only when it finds the pid file, and that
  file's start time and session match the record.
- **What the `live` lines are.** Nearly all come from a ticket agent
  refreshing a claim that `relais programme launch` handed over to it,
  while greenbelay's ticket record still names the driver. The registry
  read is right, but the record's owner is out of date. Nothing covers the
  handoff yet: the `holds-until` note on `observe_programme_claim` in
  `src/hook.rs` speaks only of relais calling `greenbelay owner claim`
  itself. See the second follow-up below.
- **`unknown`.** 3 of 143 lookups (`live`, `unknown`, `taken-over`): 2.1%,
  and under 1% if claims count. None is a drifted registry. Each is a map
  directory that resolved to no repository. Two are a `--dir ~/…` resolved
  literally against the cwd (`/Users/…/Perso/~/Developer/Perso/decisions/…`).
  One is a `greengate-wt-f39` worktree path.
- **`taken-over`.** The 1 line is a later session of the owner's own process
  taking the record over (`same_process` in `owner.rs`). Under
  `Contest::Respect` nothing else gives `taken-over`; a gone, stale or
  cleared record is journalled as `claimed`. `Contest::Steal` is reached
  only through `owner claim --steal`. It is not a steal.
- **Steal after a WARNING.** Transcripts from 2026-11-25 show 1 owner
  WARNING: a resume prompt on 2026-11-30 whose ticket's owner had cleared.
  That session ran no `--steal`. No session in the week ran `owner claim
  --steal`.
- **Resume prompts.** In the journal window: none. Drives resume with
  `drive:`, which the resume check skips on purpose. Outside the window,
  the one 2026-11-30 prompt matched a record and said so.

Verdict: keep `advise` and `greenbelay.work-owner.auto-claim` on. Nothing
is changed.

Follow-ups, for the driver to file:

- `programme_claims` resolves `--dir ~/…` without expanding the tilde.
- A launch's claim handoff does not move greenbelay's ticket record. Pushes
  are credited to the driver (the 2026-12-02 inbox line).
- The rollup drops `work-owner`, so no week-long owner measure can run once
  the journal rotates.

decided-by: agent (ADR-0080); reopen: set status = "open" in docs/programmes/follow-ups/t06-one-owner-day-7.md
