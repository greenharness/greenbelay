---
status: active
branch: prog/follow-ups/guard-judges-conditional-land-refusals
repos: [greenbelay]
adrs: []
plan-id: p-01MA5FA7D4DEVTFT40DTVYYEN7
---
# The guard judges a land the dry run refuses on remote state

## Review panel

👉 **Decide:** none — approve if judging a refusal that names a push closes the unreviewed-push path without blocking honest lands.
📍 greenbelay · 1 phase · next: Phase 1, released and installed before greengate's Phase 2. Panel: backend, lang:rust, architect, po, tui, unix (sonnet), codex.
**Changed by review:** `Landing.refused` carries the reason and the denial leads with it; one `-f`/`--force` predicate and a force-aware memo key; `record_land` keeps judgement records for allowed conditional landings; hook-denied commands write none.
**Verdicts:** 6 approve-with-changes, round 2 backend approve-with-changes; 4 carried (unix and tui code-review seats, Picture, Measure baseline, Phase 1 wording); words 841 → 1169 (×1.39, mostly fixes of wrong statements); remove 0, merge 0.

## Picture

```
greengate land --dry-run --json [--force]      (asked by the guard, 3 s)
   |- would-land                         -> Would(landing)   -> judged
   |- refused + pushed + dst  (new)      -> Would(landing)   -> judged
   |     behind-base, foreign-tip: the real land may still push
   `- refused, no pushed                 -> Refused          -> declined
```

## Goal

A land that greengate's dry run refuses because of remote state
(`behind-base`, `foreign-tip`) is still judged by the implementation-review,
preview and browser-check guards, because the real land can still push:
its base fetch can fail and skip the check, and `--force` lifts the
foreign-tip refusal. The guard also asks the dry run in the force mode the
command uses, and reads greengate's refusal reason.

## Problem

- greengate's plan "land refuses a branch behind its base"
  (`greengate:docs/plans/2026-12-18-land-refuses-branch-behind-base.md`) adds
  two refusals that depend on remote state. Its Codex review found that the
  guard treats every dry-run refusal as "publishes nothing":
  - `land::read_answer` (`crates/greenbelay-guard/src/land.rs:319`) maps
    `status: "refused"` to `Answer::Refused`;
  - `push_target.rs:574` maps that to `Push::Refused`;
  - four consumers then step aside: `implementation_review.rs:2401`,
    `preview.rs:539`, `push_browser_check.rs:168` and `features_sync.rs:115`.
- The dry run does not fetch; the real land does. When that fetch fails,
  the real land skips the base check and pushes a sha no guard judged.
- `land::ask` (`land.rs:228`) never passes `--force`, and the memo key
  (`land.rs:206`) has no force mode. The dry run of `greengate land --force`
  therefore answers for a plain land and can report a foreign-tip refusal
  that the forced land does not make.
- `read_answer` reads the refusal reason only from lines starting
  `amont: land: `; greengate prints `greengate: land: `, so every greengate
  refusal shows the fallback text "amont refuses this land".

## Non-goals

- No change to greengate: its plan adds `reason`, `pushed` and `dst` to a
  refused dry run, and this plan reads them.
- No change to the 3 s budget (`land.rs:35`). greengate's plan keeps its
  dry-run diagnostics under 2 s.
- No change to how a judged push is judged; only which answers reach it.

## Behaviour

- **A refusal that names a push is judged.** `read_answer` maps
  exit 1 with `status: "refused"`, a non-empty `pushed` and `remote`, and a `dst` under
  `refs/heads/` to `Answer::Would(landing)` with `landing.refused` set. The same
  fields under any other exit code give `Unknown`. The
  refusal is the gate's business; the guard judges what the command can
  publish. `Landing` gains `refused: Option<String>`, the refusal reason. When a
  guard denies such a landing, its text leads with the refusal and its next
  step (for `behind-base`: rebase first, then land), then the review it
  needs, so an agent does not review a head it must rebase. The journal line
  carries it. Accepted cost: an unreviewed behind head is now denied by the
  review guard as well as refused by the gate.
- **A refusal that names no push stays `Refused`.** Protected branch, dirty
  tree, no branch, and every refusal from a greengate or amont that predates
  the new fields: unchanged, so an older gate behaves as today.
- **The force mode is asked.** One predicate reads the land clause's
  `--force` or `-f`, used by `push_target.rs` and `preview.rs` alike. `dry_run`
  passes `--force` only when it is set, and the memo key is
  `(program, dir, tag, force)`. A tag land is never forced: `dry_run` clears
  `force` when `tag` is set, so a tag land has one memo entry.
- **The reason.** `read_answer` reads `reason` from the stdout JSON first,
  then a stderr line starting `greengate: land: ` or `amont: land: `. The
  fallback and the `Unknown` texts name "the gate", not `amont`.
- **A dry run that times out or errors** stays `Unknown`, which
  `push_target` already turns into `Unresolvable`, held under `deny`
  (`implementation_review.rs:2402`). Only `Refused` was declined.
- **Compatibility.** The JSON reader ignores unknown fields and accepts
  `behind: null`; a test pins it with greengate's refused, skipped and
  lease-rebased dry-run shapes.

## Non-functional

- The dry run writes nothing, so the deadline kill leaves no partial state.
- No new process or network call: the dry run is asked once per directory,
  tag and force mode per hook process, as today.

## Measure after release

- For 7 days: verdicts on refused-with-push dry runs, and guard dry-run
  timeouts, grouped by installed guard and gate version. If timeouts exceed
  1% of dry runs, fix forward keeping conditional-refusal judgement, or
  downgrade greengate to a version without conditional refusals before
  reverting this guard: a conditional-refusal gate is never left installed
  with a guard that declines those refusals.

## Code review

- greenbelay: backend, lang:rust (unix, tui left out: no command-line output changes; architect left out: the contract is greengate's JSON, reviewed in its plan)

## Phases

- [ ] Phase 1 — `crates/greenbelay-guard/src/land.rs` (`read_answer` maps a refusal naming a push to `Would`, the `greengate: land: ` prefix, `dry_run` and `ask` take the force mode, memo key), `crates/greenbelay-guard/src/push_target.rs` (passes the command's `--force` to `dry_run`), `crates/greenbelay-process/src/preview.rs` (its direct `dry_run` call at line 2110 passes the force mode, and `record_land` records allowed landings even when `refused` is set, keeping the judged sha, branch and receipt directory for `land-retry`), the `dry_run` test call at `crates/greenbelay-guard/src/land.rs:401`, and the guards' denial text (`implementation_review.rs`, `preview.rs`, `push_browser_check.rs`) leading with `refused`.

## Verification

- Unit, `read_answer`: refused with `pushed` and `dst` → `Would`; refused
  without them → `Refused`; the `greengate: land: ` and `amont: land: `
  prefixes both give the reason; `behind: null` and unknown fields parse →
  _observed at F2_.
- Unit, the memo: a plain and a forced land in the same directory are asked
  separately → _observed at F2_.
- Integration, a stub gate binary: a dry run that refuses `behind-base` with
  a `pushed` sha → the implementation-review guard judges that sha, and an
  unreviewed push is denied → _observed at F2_.
- Integration: `greengate land --force` → the stub sees `--force` in its
  arguments → _observed at F2_.
- Integration: an old-shape refusal (no `pushed`) → declined as today →
  _observed at F2_.
- Unit: refused with `pushed`, `remote` and `dst` but exit 3 → `Unknown`; no
  `remote` → `Refused`; a protected-branch refusal without `pushed` →
  `Refused` → _observed at F2_.
- Unit: `-f` and `--force` set the force mode; a forced tag land shares the
  tag's memo entry → _observed at F2_.
- Integration: the denial for an unreviewed `behind-base` landing names the
  refusal and the rebase before the review, in lines of at most 80 columns,
  and no judgement record was written because the hook denied the command →
  _observed at F2_.
- Integration: an allowed conditional landing keeps its judgement record; a
  later real refusal gives `land-retry` Held, and a landed receipt with a
  different sha gives Broken, not Unknown → _observed at F2_.
- Contract: a refused dry-run JSON copied from greengate's plan fixture
  parses to `Would` with `refused` set → _observed at F2_.
- The installed greengate accepts `land --dry-run --json --force` →
  _observed at F2_.

## Decision log

- 2026-12-18 — Split out of the greengate plan on the person's choice
  ("split the greenbelay guard into its own plan"), after Codex's blocking
  finding there. This plan lands before greengate's Phase 2.
- 2026-12-18 — A refusal is judged when it names a push, not when its
  reason is in a list: the guard then needs no list of greengate's reasons,
  and an unknown future refusal that names a push is judged, the safe side.

## Full reviews (reference)

- Round 1, all approve-with-changes: backend (23k, 21 s), lang:rust (25k, 23 s), po (18k, 19 s), tui (18k, 16 s), architect (24k, 22 s), unix (19k, 17 s). Findings and dispositions are in the greenbelay plan-review ledger; rejected: backend#5 (verification format, repository convention), architect#5 (ordering: this plan lands first, an older gate is unaffected).
- Round 2, backend approve-with-changes (23k, 20 s), carried into implementation: seat unix and tui as code-review profiles (the denial text is hook output); draw the exit-1/`remote` condition and the Unknown branch in the Picture; name the journal baseline in the Measure section.
- Codex final review (high effort), approve-with-changes: two highs applied (`record_land` keeps judgement records for allowed conditional landings, which `land-retry` reads; no guard revert while a conditional-refusal gate is installed); backend re-ran on them, both resolved. Medium carried into implementation: `land::shape` rejects `-f`, so Phase 1 must accept it there before the force predicate can see it.

<!-- panel: repos=greenbelay adds=contract reviewers=backend,lang:rust,architect,po,tui,unix,codex body-sha=2659988bf4a9 -->
