---
status: done
branch: prog/mechanical-verbs/t13-plan-review-section-verb
repos: [greenbelay]
adrs: []
ticket: decisions:mechanical-verbs/t13-plan-review-section-verb
plan-id: p-01MA1M92QDM3J8X9ENVC8933JD
---
# plan-review section fills the review section's counts

## Review panel

👉 **Decide:** none — approve if filling the counts and verdicts lines mechanically, and leaving Decide and Changed-by alone, is the right split.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, rust, tui, unix (sonnet-5-5).
**Changed by review:** `next` precedence and open array fixed; atomic write, anchor chain, counts mapping and `remove`/`merge` dropped (no ledger kind).
**Verdicts:** r1 four approve-with-changes; r2 two approve-with-changes; 8 carried; words 618 → 921 (×1.49, fixes of unverifiable statements); remove 0, merge 0.

## Goal

`greenbelay plan-review section <plan>` fills the two mechanical lines of the plan's `## Review panel` section (the `📍` counts line and the `**Verdicts:**` line) from `counts=`, the recorded verdicts and the ledger, so an agent types neither. The `👉 **Decide:**` and `**Changed by review:**` lines stay the agent's: the verb never writes them and prints which of them are missing as an open choice. Serves G3 of the mechanical-verbs programme (no hand-assembled review bookkeeping). Invariant: no judgement moves into the verb (which decision, what the review changed, what comes next).

## Non-goals

- No Decide line, no Changed-by line, no `⚠ unreviewed` line, no machine comment (t12's `--write-comment`), no `## Full reviews` section.
- No release (t14 names the tag).

## Code review

- greenbelay: backend, lang:rust, unix, tui

## Behaviour

- Usage: `plan-review section <plan.md> [--next <action>]`. The `plan-review` dispatcher gains the verb beside `record` and `stats`; USAGE names it.
- Inputs: the plan text (`counts()`; `repos` come from the machine comment's `repos=`, exit 1 when absent; the round-1 words come from `round1_body`, which looks up by `plan_id` only, so a plan with no `plan_id` gets the `words N` form), and the plan's rows in `outcomes.jsonl` selected by `plan_id` (else `plan_path`): the top round's latest row per role gives the verdicts, roles and models; the finding rows give the carried count: a finding whose latest disposition row has a `note` starting `carried` (case-insensitive). The ledger records no finding kind, so `remove`/`merge` counts are not derivable and the verb leaves that clause out; the agent adds it by hand when it applies. The ledger path is resolved as `record` and `stats` do, the render takes the rows as a parameter, and stdin is never read.
- `📍` line: `📍 <repos> · <counts in words> · next: <action>. Panel: <roles>.` Counts follow the skill's full mapping (`phases`, `PRs`, `releases`, `decisions` from `person`, `steps for you`, `merge candidates`, `words`): zero counts left out, singular for 1, and dropped in the skill's order (`words`, merge candidates, then repo names past three) to stay near 20 words; PRs equal to the repository count are always left out. `next` precedence: `--next`, then the existing line's `next:`, then the clause is omitted (never invented) and `next` joins the open list. Roles carry their model, one model named once when all seats share it.
- `**Verdicts:**` line: `**Verdicts:** <n> <verdict>, …; <k> carried; words A → B (×ratio).` The ratio is two decimals; with no round 1 on record the `words` clause is `words N`.
- Placement: an existing `📍` or `**Verdicts:**` line is replaced in place; a missing one is inserted (anchor chain: `📍` after Decide, else after a `⚠ unreviewed` line, else after the heading; `**Verdicts:**` after Changed-by, else after `📍`; both before a `📄 Full reviews:` line). The splice is bounded by the next `## ` heading and preserves line endings. The write goes to a temp file in the same directory with the original mode, then renames over the plan, and is skipped when the bytes are equal; the file is re-read just before the rename and the verb exits 1 without writing if it changed. Nothing else in the file changes, and the machine comment stays the last line.
- Open choice: the Decide and Changed-by lines are never written. When one is missing (or `next` is unset) the verb prints one JSON line on stdout, always an array such as `{"open":["decide","changed-by"]}`, and exits 0 after writing the two lines it owns (not `record`'s 3: the file is written and nothing failed; USAGE says so). With nothing open stdout is empty. Stderr is plain text, no colour or emoji: `<plan>: wrote counts and verdicts` (or `<plan>: unchanged`), then, when something is open, `still yours to give: decide, changed-by, next` with `; for next, pass --next <action>` appended when `next` is open. Exit 1, each with its own stderr message and fix: no `## Review panel` heading, no `repos=`, no ledger rows (`record them first: greenbelay plan-review record <plan> --accept role#n`), an I/O error or a changed file; exit 2: usage.
- The section is outside `plan-sha`, so the body sha is the same before and after the call and the plan-review-panel hook (which reads the transcript and the body) accepts the written plan unchanged.

## Phases

- [x] Phase 1 — `crates/greenbelay-process/src/plan_review_section.rs` (the render and the splice, pure functions taking the ledger rows as a parameter), the dispatch arm and USAGE in `review_outcomes.rs`, tests in `tests/plan_review_section.rs` and a `CHANGELOG.md` entry under Unreleased.

## Verification

- A recorded round (two seats, one `approve-with-changes`, one `approve`, one carried finding) on a plan with a Decide and a Changed-by line: after `section`, only the `📍` and `**Verdicts:**` lines differ; the Decide and Changed-by lines are byte-identical; `plan-sha --short` before equals after; `section()` still finds the section; the machine comment is the last line.
- The same plan without Decide/Changed-by lines: the two owned lines are inserted in order and stdout is `{"open":["decide","changed-by"]}`.
- Second run is a no-op (file bytes equal). A plan without the heading: exit 1. Counts wording: zero left out, singular, `PRs` dropped when equal to repos.
- Round 1 of 1000 words, final 1250: `words 1000 → 1250 (×1.25)`; no round 1: `words 1250`. Rows are selected by `plan_id`, else `plan_path`; with two rounds only the top round's latest row per role counts. `--next x` over an existing `next: y` writes `x`. No ledger rows: exit 1; bad usage: exit 2.
- `cargo test -p greenbelay-process plan_review_section`, `cargo test --test plan_review_section` and the commit gates (fmt, clippy) pass.

## Observed results

- Recorded round (backend rework → approve-with-changes, unix approve, one carried finding) on a plan with Decide and Changed-by lines: exactly two lines differ (`📍 docs · 1 phase · 14 words · next: Phase 1. Panel: backend, unix (sonnet-5-5).` and the Verdicts line), Decide and Changed-by are byte-identical, the machine comment is last, `plan-sha --short` is equal before and after, and a second run prints `unchanged` and writes nothing (`it_fills_the_two_owned_lines_and_leaves_decide_and_changed_by_alone`). The panel hook binds to that body sha and reads the transcript, so it accepts the plan unchanged; this was checked through the sha, not by running the hook.
- A plan with no Decide, Changed-by or `📍` line: stdout `{"open":["decide","changed-by","next"]}`, exit 0, lines inserted by the anchor chain (`a_flag_beats_the_line_and_missing_lines_are_named_open`). `--next x` beats an existing `next: y`.
- No ledger rows, no heading, no machine comment: exit 1 with the fix named; `--bogus`, `--next` with no value: exit 2 (`it_refuses_a_plan_it_cannot_fill`).
- Unit tests: counts drop order, ratio and zero-round-1 fallback, carried keyed per reviewer and round, CRLF, fenced heading, atomic write keeping mode 0640 and refusing a concurrent change.
- `cargo test -p greenbelay-process plan_review_section` and `cargo test --test plan_review_section` green; the commit gates (fmt, clippy, 27 checks) pass.

## Decision log

- Picture: skipped. A string-splice verb has no flow worth drawing.
- Round 1 of the panel was not recorded in the ledger before the plan was edited (the order was missed), so this plan has no recorded round 1.
- Deliberate departures: the `remove`/`merge` clause is not written (the ledger records no finding kind); a hook run is not part of the tests, only the body sha it binds to; the temp-file window before the rename stays (best effort, as the plan says).
- Not built, round 2 carried: a `Row` type for ledger rows (the crate reads rows as `Value` throughout), a typed error enum (the crate returns strings), `O_EXCL` temp names or signal cleanup (a stray `.p.md.section.<pid>` after Ctrl-C is harmless).

## Full reviews (reference)

- Round 1 (backend, rust, tui, unix): approve-with-changes each; every high and medium finding applied (see Changed by review).
- Round 2 (backend, rust): approve-with-changes; carried into implementation: the carried count spans all rounds keyed by finding id and matches `carried` as a whole word; a hook for the changed-since-read test; a zero-word round 1 falls back to `words N`; tests for CRLF, mode 0640, each anchor case, the 20-word drop order and the hook run.
- Round 1 was not recorded in the ledger before the edit (the order was missed), so `plan-review record` has no round 1 for this plan.

## Implementation review

- implementation-review (opus): round 1 approve-with-changes (3 blocking style rules, `carried` keyed per round), fixed; Delta approve-with-changes (symlink and parsing tests), fixed; confirming Delta approve.
- code-review backend, lang:rust, unix, tui: round 1 approve-with-changes, Delta and confirming Delta approve; fixed: per-round `carried` key, fsync and symlink target, `--`/`--help` parsing, `Trim` and `Open` enums, error texts; `deliberate: typed Row and error enum are crate-wide conventions`, `deliberate: stray temp file after Ctrl-C`.

<!-- panel: repos=greenbelay adds= reviewers=backend,language,tui,unix body-sha=0db1cddfa154 -->
