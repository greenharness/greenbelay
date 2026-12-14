---
status: done
branch: prog/follow-ups/t49-journal-approval-deny-cause
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t49-journal-approval-deny-cause
plan-id: p-01M9SY983SBRVC6C0M3E1CGATS
---
# The journal's approval deny carries its cause

## Review panel

👉 **Decide:** none — approve if the journal's cause tail is the whole ask.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** the excerpt keeps the cause's tail, as the 200-character cap would cut `or git timed out`; the stance mapping is pinned; the phases are one.
**Verdicts:** round 1 all approve-with-changes (13 accepted, 1 rejected); round 2 backend, lang:rust, tui approve-with-changes, unix approve; 8 carried into implementation; words 465 → 556 (×1.20).
📄 Full reviews: docs/plans/2026-12-14-journal-approval-deny-cause.reviews.md

## Picture

```
push to feat/x, plan names ticket app:p/t01
  needs_preview
    Standing::Approval { blocker: Some(Ticket(cause)) }
      -> Needs::Unapproved { mockup, cause: Some(cause) }
  confirm
    -> YesSaying { excerpt: "cause: <tail>", reason }
  journal: push-preview deny ... cause: <tail>
  stderr cause:/fix:, stance and remedy: unchanged
```

The picture shows that a rejected ticket's cause reaches the journal's deny
line through the existing confirm path; nothing else in the gate changes.

## Goal

A `push-preview` deny that a programme ticket's rejection causes carries that
cause in its journal line, not only on stderr. A later count can then tell a
map-read miss (`… or git timed out`) from a real cause such as an unapproved
plan, which the bare line cannot (t24, Resolution point 2).

## Non-goals

The stderr text (`cause:` / `fix:`), the finding, the stance, the exit code and
which pushes are held stay byte-identical. A push that names no ticket keeps
its bare line. No new journal field, rule id or fixed tag per cause site.

## Code review

- greenbelay: backend, lang:rust, unix, tui

## Behaviour

When the programme pass rejects the ticket a landed plan names (any cause
stderr prints as `cause:`), on any branch, the journal's `push-preview` deny
line carries `cause: <tail>` as its excerpt, where the command span was.
`<tail>` is stderr's cause text, whitespace collapsed; when longer than 150
characters, its last 150 prefixed `…`, because the journal's 200-character cap
would cut the words that tell a miss apart (`or git timed out`) from the end.
The stance, reason and remedy are unchanged: `confirm` returns
`YesSaying { floor: mockup.then_some(Deny), ceiling: None, reason:
finding.reason, excerpt, remedy: None }`.

A push that names no ticket, or whose ticket the pass accepts but whose
approval is still missing, journals the bare span as before.

## Phases

- [x] Phase 1 — `Needs::Unapproved` carries `cause: Option<String>`, and
  `confirm` in `push_preview.rs` journals it as the excerpt (two constructions in `preview.rs`, one match in `push_preview.rs`), with
  tests in `tests/preview.rs`: `crates/greenbelay-process/src/preview.rs`,
  `crates/greenbelay-process/src/push_preview.rs`, `tests/preview.rs`.
  Tests: a feature branch with a closed ticket journals `cause:` plus the
  tail of the stderr cause; a mockup push with a rejected ticket still denies
  at Deny; a cause over 150 characters journals one line ending with its
  last words; a multi-line parse error journals one line; a feature branch
  naming no ticket journals the whole line equal to the bare form.

## Verification

- `cargo test --test preview`: the new tests pass and every existing
  `preview` test passes unchanged.
- `cargo test -p greenbelay-process --lib` passes.
- `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` are clean.
- Closed ticket on `feat/x` → the journal line ends `cause: <tail>`, and
  `<tail>` is the last 150 characters of stderr's `cause:` text after
  whitespace collapse.
- Map-read miss (`… or git timed out`) → the journal keeps `or git timed out`.
- No-ticket push → the journal line equals the bare span line.

## Observed (before the push)

Input → expected → actual, each a test run in this worktree:

| Input | Expected | Actual |
|---|---|---|
| closed ticket on `feat/x` | journal `cause:` line ends with stderr's cause tail | as expected (`a_feature_branch_held_by_a_rejected_ticket_journals_its_cause`) |
| map missing, ticket open | journal carries `cannot be read` cause | as expected (`an_unreadable_map_journals_the_read_miss_as_its_cause`) |
| `prog/` branch, cause with no drive fix | cause journaled, no `ticket-rejected` | as expected (`a_drive_branch_whose_cause_has_no_fix_journals_the_cause_not_ticket_rejected`) |
| `feat/x` naming no ticket | no `cause:` in stderr or journal | as expected (`a_feature_branch_naming_no_ticket_journals_no_cause`) |
| picked mockup with a cause | `floor` Deny, `ceiling` none, finding's reason | as expected (unit `an_unapproved_push_keeps_its_stance_with_or_without_a_cause`) |
| cause over 150 characters, multi-byte, multi-line | one line, `…` then last 150 characters, no panic | as expected (unit `a_cause_is_journalled_on_one_line_keeping_its_tail`) |

Deviations from the phase text: the no-ticket test asserts the absence of
`cause: ` and that the journal line carries the push span, not whole-line
equality with the bare form; a `prog/` branch whose cause has a drive fix
keeps its `ticket-rejected <branch> <tag>` line (t35), so "any branch" holds
for causes without a fix; the picked-mockup stance is pinned by a unit test, not an integration test;
the `Needs` sites are two constructions in
`preview.rs` and one match in `push_preview.rs`, not five matches; the multi-line case is
a unit test, not an integration test. Stderr is unchanged by construction (its
`eprintln!` runs before `Needs` is chosen), and no test diffs captured stderr
bytes against a baseline.

Counts: `cargo test --test preview` 107 passed; `cargo test -p greenbelay-process --lib`
508 passed (5 in `push_preview`); `cargo clippy --all-targets -- -D warnings`
clean; `cargo fmt --check` clean.

## Decision log

- 2026-12-14 — the cause replaces the command span in the excerpt, as
  `ticket-rejected` does on `prog/` branches (t35); stderr alone cannot be
  counted later. The excerpt carries the tail, not a fixed tag per cause site:
  a tag needs a field at about twenty `programme_cause` sites.

## Implementation review

- implementation-review: round 1 approve-with-changes, delta approve; fixed the flag argument (now `floor: Option<Stance>`) and the weak names; 15 candidates ruled.
- backend, unix, tui: approve in round 1; low findings (stance reason comment, test collapse) folded in.
- lang:rust: round 1 approve-with-changes, delta approve; `_ =>` in the test match is `deliberate: any other variant still fails the test`.
- `deliberate: causes are refs and file paths, so no redaction of a cut cause`.

## Outcome

The push-preview deny's journal line carries `cause: <tail>` for a ticket the programme pass rejects; stderr is unchanged. Tests, clippy and fmt pass on the pushed tree.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=fecb5347abaf -->

