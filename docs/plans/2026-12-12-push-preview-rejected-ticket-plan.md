---
status: active
branch: prog/follow-ups/t35-push-preview-rejected-ticket-plan
repos: [greenbelay]
ticket: greenbelay:follow-ups/t35-push-preview-rejected-ticket-plan
plan-id: p-01M9KTNXGJYPFBSBVW0ESYKZNN
---
# push-preview names the cause when a prog/ plan's ticket is rejected

## Review panel

👉 **Decide:** none — approve if a drive-only cause-specific fix on `prog/` branches is the whole ask.
📍 greenbelay · 2 phases · next: Phase 1. Panel: backend, rust, tui, unix (sonnet).
**Changed by review:** causes narrowed to map `status`, tests assert exact tokens, journal carries a cause word.
**Verdicts:** 4 approve-with-changes in round 1; backend delta approve-with-changes, applied; codex not installed.

## Goal

A `prog/<slug>/<id>` push whose plan names a `ticket:` the programme pass
rejects gets the remedy for that cause, never the person-approval one a drive
cannot follow.

## Non-goals

Other branches keep the person-approval remedy. The pass's accept/reject
logic is unchanged. No prompting is added and the hook does not read stdin.

## Code review

- greenbelay: backend, lang:rust, unix, tui

## Behaviour

For a `prog/` push, the pass's three rejections each print a cause and a fix
on stderr and in the finding, and journal `ticket-rejected <branch> <cause>`:

- ticket `status` not `open` (closed): the fix leads with `HELD ticket closed`
  (the default) and reopens the ticket on the map repo's default branch only
  if the ticket shows the work is unfinished;
- map `status` neither `approved` nor `standing` (for example `proposed`):
  approval is the person's, so report `HELD map not approved`;
- ticket `repos` omits this repository: add it to `repos` there.

Any other rejection (unreadable map, unknown front matter key, missing or
undated approval, malformed ticket key) and any non-`prog/` branch keep
today's text. Diagnostics stay plain stderr text, stdout stays empty, and the
hook's exit status is unchanged.

## Phases

- [ ] Phase 1 — `Cause` gains `drive_fix`; `preview.rs` routes a rejected
  ticket on a `prog/` branch to `Needs::TicketPlan` with a cause (`closed`, `map-unapproved`, `repos-omits`) that the journal line carries:
  `crates/greenbelay-process/src/programme.rs`,
  `crates/greenbelay-process/src/preview.rs`,
  `crates/greenbelay-process/src/push_preview.rs`
- [ ] Phase 2 — one test per cause plus a feature-branch control, all named
  `*drive*`: each cause test asserts stderr and the finding carry the drive
  fix and not "ask the person to approve the preview", and that the journal
  has `ticket-rejected prog/p/t01` followed by that test's cause word; the control asserts a non-`prog/` branch
  keeps the person-approval text and journals no `ticket-rejected`:
  `tests/preview.rs`

## Verification

`cargo test --test preview drive` runs and passes the four new tests (three
causes and the control) and the existing t33 `preview` tests unchanged; clippy and fmt are clean.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=010e78d1551e -->
