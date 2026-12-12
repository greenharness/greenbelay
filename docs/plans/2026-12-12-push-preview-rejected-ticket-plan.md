---
status: done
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

- [x] Phase 1 — `Cause` gains `drive_fix`; `preview.rs` routes a rejected
  ticket on a `prog/` branch to `Needs::TicketPlan` with a cause (`closed`, `map-unapproved`, `repos-omits`) that the journal line carries:
  `crates/greenbelay-process/src/programme.rs`,
  `crates/greenbelay-process/src/preview.rs`,
  `crates/greenbelay-process/src/push_preview.rs`
- [x] Phase 2 — one test per cause plus a feature-branch control, all named
  `*drive*`: each cause test asserts stderr and the finding carry the drive
  fix and not "ask the person to approve the preview", and that the journal
  has `ticket-rejected prog/p/t01` followed by that test's cause word; the control asserts a non-`prog/` branch
  keeps the person-approval text and journals no `ticket-rejected`:
  `tests/preview.rs`

## Verification

`cargo test --test preview drive` runs and passes the four new tests (three
causes and the control) and the existing t33 `preview` tests unchanged; clippy and fmt are clean.

## Observed (before the push)

Each test drives the real hook (`git push -u origin prog/p/t01`) in a fixture repository; input → expected → actual:

| Input | Expected | Actual |
|---|---|---|
| plan names `app:p/t01`, ticket `status = "closed"` | stderr `fix: HELD ticket closed: push nothing.…`; same text in the finding; journal `ticket-rejected prog/p/t01 closed`; no `preview register` | as expected |
| map `status = "proposed"` | `HELD map not approved: push nothing.…`; journal `… map-unapproved` | as expected |
| ticket `repos = ["other"]` | `Add "app" to \`repos\` in …t01.md…`; journal `… repos-omits` | as expected |
| `feat/x` with the closed ticket | person-approval remedy, `preview register`, no `ticket-rejected` | as expected |

`cargo test --test preview`: 103 passed; `-p greenbelay-process --lib`: 474 passed; clippy `-D warnings` clean.

## Implementation review

- implementation-review: round 1 approve-with-changes (6 findings), fixed or closed here; delta on the fixes approve-with-changes, its two open findings were this record and the ticks.
- backend: approve-with-changes; findings fixed; delta approve.
- lang:rust: approve-with-changes; `DriveFix` struct, `reason` rename, `if drive` fixed; `tag` stays `&'static str` and the excerpt stays in `needs_preview`, `deliberate: smaller change`; delta approve.
- unix: approve.
- tui: approve-with-changes; HELD-first wording fixed; delta approve.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=c24c500a7832 -->
