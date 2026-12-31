---
status: done
branch: prog/follow-ups/f442-plan-panel-phases-heading-seats-full-panel
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/f442-plan-panel-phases-heading-seats-full-panel
plan-id: p-01MB563N8ABC657R41QCJFA3DV
---
# Phase headings are phases

## Review panel

👉 **Decide:** none — approve if a `### Phase <n>` heading should count as a phase.
**Changed by review:** nested decision spans; repeated phase numbers open nothing; the `phases:0` advice names the accepted forms.

📍 greenbelay · 1 phase · 1 release · 1074 words · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-6).
**Verdicts:** 4 approve-with-changes; 3 carried; words 711 → 1074 (×1.51).
📄 Full reviews: [reviews](2026-12-31-phase-headings-are-phases.reviews.md), codex (gpt-6-astra): 1 carried.

## Picture

```
 today                              after this plan
 -----                              ---------------
 "### Phase 1: x" --> not a phase   "### Phase 1: x" --> Phase 1 + paths
        |                                  |
        v                                  v
 phases:0 --> seats=areas           phases:2 --> seats=paths
 (6 seats, po and architect)        (4 seats, from the .py files)
```

A plan's phase heading used to be skipped, so the panel came from every area;
after this plan it opens a phase, so the panel comes from the files it names.

## Goal

`plan-panel` reads a phase written as a `### Phase <n>` heading under
`## Phases`, so such a plan is seated from the files it names instead of every
area of its repositories. The f276 plan in trade-agents was written that way:
its two phases each named the same test file, `plan-panel` counted
`phases:0`, printed `seats=areas`, and seated `architect` and `po` as well.
Rewriting its two headings as bullets gives `seats=paths` and four seats.

Cause: `scan` in `file_types.rs` opens a phase only at a top-level `- ` or
`* ` item. Of the 1,304 distinct plans under `~/Developer/Perso/*/docs/plans`
with a `## Phases` section, 150 write `### Phase` headings; 113 of those also
have top-level bullets, and today each such bullet counts as a phase of its own.

## Non-goals

- Phases written as a numbered list (`1. …`): the ticket asks about headings;
  they keep their seats from areas. Reported as a leftover.
- The seat table (decisions ADR-0061): a `.py` test file of a repository with
  a command line still seats `unix` and `tui`.
- `next_open` (the plan's next open checkbox) and `plan_time`'s `phase_count`,
  which already finds `Phase N` in a heading.
- A plan whose `## Phases` holds no `### Phase <n>` heading parses as today.

## Code review

- greenbelay: backend, lang:rust, tui (unix left out: no flag, exit status or stdout format changes)

## Behaviour

Inside `## Phases`, outside code fences:

- A heading `### Phase <n>…` whose `<n>` starts with a digit, with or without
  a `[ ] `/`[x] ` before `Phase`, opens a phase labelled `Phase <n>`. It ends at
  the next `### Phase <n>` heading, `### 🧑` heading, or the section's end. Its
  paths are those named in the heading and in everything under it.
- Under such a heading, a top-level bullet is the phase's text, not a phase.
  Any other heading (`### Tests`, `#### Detail`) is the phase's text too, so a
  path named there still seats its reviewer.
- A top-level `- 🧑` bullet under it is a decision, as a `- 🧑` item is today:
  counted in `person:` and shared by every slice. The phase stays one
  `PhaseSpan` whose `lines` cover the decision, so `phases:` counts it once;
  the decision is a second span nested in it and listed after it, so
  `slice_of`'s owner loop gives those lines to the decision. It ends at the
  next unindented non-blank line. `scan` tracks the open heading phase apart
  from `out.last()`, so a path on a later bullet still belongs to the phase.
- A `### 🧑 …` heading other than `### 🧑 Your steps`, after a heading phase,
  is a decision and ends the phase. Everything under it, its option bullets
  included, is the decision's until the next `### Phase <n>` or `### 🧑`
  heading or the section's end.
- `### 🧑 Your steps` keeps its meaning and ends the phase. Items after the
  block read as they do today, until the next `### Phase <n>` heading.
- Bullets before the first `### Phase` heading stay items, as today.
- A `### Phase <n>` heading whose `<n>` already labels an earlier item or
  heading phase (a checklist's detail section, a `### Phase 1 record`) opens
  nothing: it is any other heading, the text of the heading phase it sits in,
  or read as today when none is open.
- When Phases has text but no phase is read (`phases:0`), the
  `plan-names-no-paths` advice, in the hook and on `plan-panel`'s stderr, says
  `no phase read under ## Phases; write each as a "- " item or a "### Phase <n>" heading, with its files in backticks`
  in place of `name the files each phase touches`.

`SLICE_RULE` stays `slice/1`: a bullet plan's slices are byte-identical, and a
heading plan's slice sha covers the kept text, so it moves when the text does.
A bump would make every sliced review in flight stale for nothing. A heading
plan reviewed before the upgrade is regrouped, so its slice sha can move with
no edit and `plan-panel` can print `panel=delta`; the release note says so.

## Phases

- [x] Phase 1 — read the headings, with tests, the doc line (which forms are
  read as a phase: a top-level item or a `### Phase <n>` heading; a numbered
  list is not) and the release note: `tests/plan_review.rs`,
  `crates/greenbelay-process/src/file_types.rs`,
  `crates/greenbelay-process/src/plan_review.rs`, `docs/plan-review.md`,
  `CHANGELOG.md`

## Verification

- `cargo test -p greenbelay-process`: a test feeds the f276 plan's Phases
  section to `seat` over a tree with areas `cli`, `contract` and `lang:python`,
  and expects `SeatSource::Paths` and classes `cli`, `lang:python`, without
  `contract`. It fails before the change.
- Unit tests in `file_types.rs` cover: bullets under a heading; a path in the
  heading; `### Tests` after a phase; a decision bullet mid-phase with a path
  after it; a `### 🧑` decision heading; the steps block then a further heading;
  a fenced `### Phase 9`; a phase naming no file; option bullets under a `### 🧑`
  decision heading; a repeated phase number, after an item and after a heading.
- On a heading plan with a mid-phase decision, `plan_text::slice` keeps the
  decision when it drops its phase and keeps the phase's later text when it
  keeps the phase, and `counts` gives `phases:1` and `person:1`. On a bullet
  plan, a `slice` sha pinned from the current build is unchanged.
- A numbered-list plan gets the advice that names the two forms.
- The built binary on the real f276 plan prints `seats=paths`, `phases:2` and
  no `plan-review-architect` or `plan-review-po`.
- The old and new binary run over copies of every plan under
  `~/Developer/Perso/*/docs/plans` with a `## Phases` section (`plan-panel`
  writes `plan-id:` into the file it reads). Without a `### Phase <n>` heading:
  same stdout (`counts=` included) and exit status, and the same stderr except
  the new advice. With one: each differing line is listed, no phase
  number counts twice, and no plan goes from `seats=paths` to `seats=areas`
  unless one of its heading phases names no file.

### Observed (2026-12-31)

- `cargo test -p greenbelay-process --lib`: 580 passed, 0 failed.
  `--test plan_review`: 68 passed, 0 failed, 1 ignored. They
  hold the f276-shaped `seat` test and every unit case listed above.
- The f276 plan: `seats=paths`, `phases:2`, four seats, no architect or po.
- 6.40.0 against this tree, on copies of 1,468 plans. The 1,310 without a phase
  heading give the same stdout and exit status; 19 also get the new advice. Of
  the 158 with one: 45 go from areas to paths, 77 stay on paths, 5 stay on areas,
  none goes from paths to areas, and 31 exit 1 in both (20 have no machine
  comment, 11 name a repository that is not there). No `phases:` is over the
  distinct `<n>` plus the unnumbered items. The 116 differing lines are in
  `attestations/f442-phase-headings/heading-diff.txt`.
- The pinned slice sha is what 6.40.0 prints for that plan.

## Decision log

- 2026-12-31 — the advice says `"### Phase 1" heading (numbered in digits)`
  instead of `"### Phase <n>" heading`, because `### Phase two` is not read.
- 2026-12-31 — a dotted number (`Phase 1.2`) is a phase of its own, because it
  would have folded into `Phase 1`.
- 2026-12-31 — an item `- Phase 1` after a steps block that follows
  `### Phase 1` counts again, because items after the block read as today.
- 2026-12-31 — the branch also refreshes the vendored decisions pack, which
  worktree-task's Start asks of every task branch.

## Full reviews (reference)

See the reviews file linked above.

## Implementation review

- implementation-review (opus): round 1 approve-with-changes (117k, 60 s), delta approve-with-changes (55k), confirming delta approve-with-changes (39k), its one finding fixed here.
- code-review backend: approve-with-changes (59k), delta approve; bold and dotted numbers fixed.
- code-review lang:rust: approve-with-changes (66k), delta approve; `deliberate:` the state of `scan` stays in commented locals, to leave the item path as it was.
- code-review tui: approve-with-changes (46k), delta approve; advice and doc wording fixed.

## Outcome

Merged in #676 on 2026-12-31 (merge commit 5499da621). On the merged head,
`cargo test -p greenbelay-process` and `cargo test --test plan_review` passed,
and `greensummit/push-gate` was green. No local run of the full workspace
suite finished: relais run-663e6a315497f-15ca7 hit its 1200 s limit twice on
the candidate and also on the base, with no failing test in the logs up to the
cut. The repository is in `rnd` mode, so main runs the suite after the merge.
The ticket's Resolution on the decisions branch is still open.

- 2026-12-31 — this plan has a second, docs-only pull request, an exception to
  one implementation pull request per repository: #676 merged with the plan
  still `active` and held, and this one closes it.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,tui,unix body-sha=aeac9dbbb1ae -->
