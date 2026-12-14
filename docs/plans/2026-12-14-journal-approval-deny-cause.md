---
status: active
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

- [ ] Phase 1 — `Needs::Unapproved` carries `cause: Option<String>`, and
  `confirm` in `push_preview.rs` journals it as the excerpt (the `Needs`
  consumers are the 5 matches in `preview.rs` and `push_preview.rs`), with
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

## Decision log

- 2026-12-14 — the cause replaces the command span in the excerpt, as
  `ticket-rejected` does on `prog/` branches (t35); stderr alone cannot be
  counted later. The excerpt carries the tail, not a fixed tag per cause site:
  a tag needs a field at about twenty `programme_cause` sites.

## Outcome

Filled when the plan closes.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=fecb5347abaf -->

