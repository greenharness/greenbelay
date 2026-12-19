---
status: done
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
  exit 1 with `status: "refused"`, a non-empty `branch`, `pushed` and `remote`, and a `dst` under
  `refs/heads/` to `Answer::Would(landing)` with `landing.refused` set. The same
  fields under any other exit code give `Unknown`. The
  refusal is the gate's business; the guard judges what the command can
  publish. `Landing` gains `refused: Option<Refusal>`, the refusal reason and
  the `base` the gate names. When a
  guard denies such a landing, its text leads with the refusal and its next
  step (for `behind-base`: ``Fix: `git rebase <base>`, then land again.``;
  `foreign-tip` and any other reason have their own line), then the review it
  needs, so an agent does not review a head it must rebase. The journal line
  carries it. Accepted cost: an unreviewed behind head is now denied by the
  review guard as well as refused by the gate.
- **A refusal that names no push stays `Refused`.** Protected branch, dirty
  tree, no branch, and every refusal from a greengate or amont that predates
  the new fields: unchanged, so an older gate behaves as today.
- **The force mode is asked.** One predicate, `land::mode_of`, reads the land
  clause's `--force` or `-f` as a `LandMode` (`Plain`, `Forced`), used by
  `push_target.rs` and `preview.rs` alike. `dry_run` passes `--force` only for
  `Forced`, and the memo key is `(program, dir, tag, mode)`. A tag land is
  never forced: `dry_run` reads a tag land as `Plain`, so a tag land has one
  memo entry.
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

- [x] Phase 1 — `crates/greenbelay-guard/src/land.rs` (`read_answer` maps a refusal naming a push to `Would`, the `greengate: land: ` prefix, `dry_run` and `ask` take the force mode, memo key), `crates/greenbelay-guard/src/push_target.rs` (passes the command's `--force` to `dry_run`), `crates/greenbelay-process/src/preview.rs` (its direct `dry_run` call at line 2110 passes the force mode, and `record_land` records allowed landings even when `refused` is set, keeping the judged sha, branch and receipt directory for `land-retry`), the `dry_run` test call at `crates/greenbelay-guard/src/land.rs:401`, and the guards' denial text (`implementation_review.rs`, `preview.rs`, `push_browser_check.rs`) leading with `refused`.

## Verification

Observed at F2 on 97f9ee4f, and again on 364bac56 after the rebase onto
main (tests named; `land.rs` tests are `land::tests::*`, the hook tests are
in `tests/implementation_review.rs`).

- Unit, `read_answer`: refused with `pushed` and `dst` → `Would`; refused
  without them → `Refused`; the `greengate: land: ` and `amont: land: `
  prefixes both give the reason; `behind: null` and unknown fields parse →
  passed: `a_refusal_that_names_a_push_is_judged_with_its_reason`,
  `a_refusal_without_a_push_remote_or_branch_stays_refused`,
  `the_reason_comes_from_json_then_either_stderr_prefix`,
  `greengates_skipped_and_rebased_shapes_and_unknown_fields_parse`.
- Unit, the memo: a plain and a forced land in the same directory are asked
  separately → passed: `each_mode_is_asked_and_memoised_apart` (stub call
  log: plain, `--force`, `--tag v1`, each once).
- Integration, a stub gate binary: a dry run that refuses `behind-base` with
  a `pushed` sha → the implementation-review guard judges that sha, and an
  unreviewed push is denied → passed:
  `a_land_refused_behind_its_base_is_still_judged_and_keeps_its_record`.
- Integration: a forced land → the stub sees `--force` in its arguments →
  passed: the same test (`bin/calls` holds `land --dry-run --json --force`).
- Integration: an old-shape refusal (no `pushed`) → declined as today →
  passed: `a_land_amont_refuses_is_not_held`.
- Unit: refused with `pushed`, `remote` and `dst` but exit 3 → `Unknown`; no
  `remote`, no `branch` or a tag `dst` → `Refused`; a protected-branch
  refusal without `pushed` → `Refused` → passed: the two `read_answer` tests
  above.
- Unit: `-f` and `--force` set the force mode; a forced tag land shares the
  tag's memo entry → passed: `short_and_long_force_are_both_read`,
  `each_mode_is_asked_and_memoised_apart`.
- Integration: the denial for an unreviewed `behind-base` landing names the
  refusal and the rebase before the review, in lines of at most 80 columns,
  and no judgement record was written because the hook denied the command →
  passed: the hook test above ("The gate refuses this land: behind-base.",
  then ``Fix: `git rebase origin/main`, then land again.``, then
  `review-brief`; no file under `previews/lands/<id>`).
- Integration: an allowed conditional landing keeps its judgement record; a
  later real refusal gives `land-retry` Held, and a landed receipt with a
  different sha gives Broken, not Unknown → passed: the hook test above
  (record present; refused receipt silent; other sha said, journalled
  ` broken `).
- Contract: a refused dry-run JSON copied from greengate's plan → parses to
  `Would` with `refused` set → passed, with greengate's plan field set
  (`BEHIND`, `SKIPPED`, `REBASED`); greengate's own fixture lands with its
  Phase 2.
- The installed greengate accepts `land --dry-run --json --force` →
  greengate 6.17.0 in this worktree: exit 0, `"status":"would-land"`,
  `"lease":true`.

## Implementation review

- implementation-review: approve-with-changes, Delta approve-with-changes; post-rebase Delta (pack refreshed) approve-with-changes, its ETXTBSY stub finding fixed, confirming Delta approve (71k+53k+71k+30k, 66+49+55+33 s).
- backend: approve-with-changes, Delta approve, post-rebase approve; tautological record test replaced by an end-to-end hook test (41k+33k+36k, 22+9+15 s).
- lang:rust: approve-with-changes, Delta and post-rebase approve-with-changes, confirming approve; deliberate: string-keyed refusal kind and `land-refused=<first word>`, `field()` over a typed struct, success-only test cleanup, all in the `RefusalKind` follow-up (55k+33k+35k+18k, 32+8+15+7 s).
- tui: approve-with-changes, Delta approve; denial names `git rebase <base>`; deliberate: no unit test of the `foreign-tip` line, the reason is untested end to end until greengate's Phase 3 (38k+32k, 21+7 s).

## Decision log

- 2026-12-18 — Split out of the greengate plan on the person's choice
  ("split the greenbelay guard into its own plan"), after Codex's blocking
  finding there. This plan lands before greengate's Phase 2.
- 2026-12-18 — A refusal is judged when it names a push, not when its
  reason is in a list: the guard then needs no list of greengate's reasons,
  and an unknown future refusal that names a push is judged, the safe side.
- 2026-12-19 — Built through relais; two verify runs never judged the
  candidate (the full cargo-test gate timed out at 1200 s behind the host
  slot queue, then the queue directory vanished), so the candidate was
  applied by hand and its tests run through `greengate slot run`. Round-1
  fixes were made by hand for the same reason. Code review seats: backend
  and lang:rust as declared, plus tui as carried by round 2; unix was not
  seated (the change prints no command-line output of its own).
- 2026-12-19 — PR #566's windows job failed to compile: the new
  `fake_amont_behind` helper calls the unix-only `common::write_fake`. Fixed
  with `#[cfg(unix)]` on the helper (its one caller was already unix-only),
  checked with `cargo check --target x86_64-pc-windows-gnu`; the
  implementation-review Delta approved (25k, 32 s).

## Full reviews (reference)

- Round 1, all approve-with-changes: backend (23k, 21 s), lang:rust (25k, 23 s), po (18k, 19 s), tui (18k, 16 s), architect (24k, 22 s), unix (19k, 17 s). Findings and dispositions are in the greenbelay plan-review ledger; rejected: backend#5 (verification format, repository convention), architect#5 (ordering: this plan lands first, an older gate is unaffected).
- Round 2, backend approve-with-changes (23k, 20 s), carried into implementation: seat unix and tui as code-review profiles (the denial text is hook output); draw the exit-1/`remote` condition and the Unknown branch in the Picture; name the journal baseline in the Measure section.
- Codex final review (high effort), approve-with-changes: two highs applied (`record_land` keeps judgement records for allowed conditional landings, which `land-retry` reads; no guard revert while a conditional-refusal gate is installed); backend re-ran on them, both resolved. Medium carried into implementation: `land::shape` rejects `-f`, so Phase 1 must accept it there before the force predicate can see it.

<!-- panel: repos=greenbelay adds=contract reviewers=backend,lang:rust,architect,po,tui,unix,codex body-sha=2659988bf4a9 -->
