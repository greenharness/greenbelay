+++
status = "standing"
+++
# greenbelay: follow-ups found while doing other work

## Destination

Every follow-up a session noticed outside its own task, and every measure a
plan scheduled for later, is either answered or closed as not worth doing.
Reached when no ticket here is open.

## Notes

- Filed from a session's inbox at its boundary (worktree-task Handoff), one
  task ticket per line, and from a plan's dated check (ADR-0077).

## Decisions so far

- [t07](t07-unqueued-on-greengate-only-hosts.md): a greengate-only host
  already confirmed; the unqueued advice names the gate found, says `--now`
  only from greengate 5.0, and marks an echoed command cut at eight words
  (#352).
- [t05](t05-clear-at-boundary-cap-test-flake.md): the cap test's clock was
  the Stop's 2-second deadline; the Stop tests pin
  `GREENBELAY_STOP_DEADLINE_MS` long, and the shipped deadline stays 2 s.
- [t02](t02-three-sessions-one-owner.md): owner records per worktree and
  ticket, read against Claude Code's session registry (an ADR-0039
  exception); the resume prompt is checked, and pushes are credited only on
  publication evidence (greenbelay 6.13.0).
- [t01](t01-push-browser-check-day-7.md): push-browser-check stays at
  advise on day 7 (57% passes, under 70%; 0 of 47 measured advices
  unreachable); day 14 is [t09](t09-push-browser-check-day-14.md), due
  2026-12-05.
- [t08](t08-changelog-keep-both-review-test.md): the CHANGELOG
  notes-moved key holds for a keep-both rebase and misses on a rule-file
  change or a heading put back; four tests (one a control), no production change.
- [t22](t22-programme-module-tidy.md): `repo_read` holds the three shared
  helpers (no `preview`/`programme` cycle); the map-read wait is bounded by
  the shared deadline (a late exit is now a miss); deadline tests added.
- [t30](t30-bounded-run-review-leftovers.md): `run_bounded_for` moved into
  `bounded_run` and returns `RunError`; the holds-until applies to the Slot
  spawn window, and `features_block::Program` is `pub(crate)` (#431).

- [t33](t33-push-preview-names-missing-ticket-plan.md): a
  `prog/<slug>/<id>` push with no plan naming `ticket:` gets the plan remedy
  (add the plan, or fix the plan's adding commit), never the person-approval
  one (#451); a rejected ticket is [t35](t35-push-preview-rejected-ticket-plan.md).
- [t34](t34-cargo-test-locked-parity.md): `--locked` came off the
  `pre-commit cargo-test` declaration, not onto CI's step (greengate's built-in
  gate accepts only `--workspace` and `--all-features`; job `msrv` holds the
  lockfile); `greengate tree-parity` prints nothing (#454).
- [t35](t35-push-preview-rejected-ticket-plan.md): a `prog/` push whose plan
  names a ticket the pass rejects prints that cause's own fix (ticket closed,
  map not approved, or `repos` omits the repository), never the
  person-approval one; each journals `ticket-rejected` (#457).
- [t32](t32-ticket-only-owner-claim.md): the `relais programme claim`
  observer is deleted (relais 0.108.0 carries #785); `owner claim --ticket`
  from a main checkout claims the ticket alone, and claim and release name
  the session by `CLAUDE_CODE_SESSION_ID` (#452); a record read while the
  registry lags is [t38](t38-live-record-while-registry-lags.md).
- [t38](t38-live-record-while-registry-lags.md): `cleared` stays for a
  record whose registry file names another session (the lag looks the same as
  a real `/clear`); a test pins both reads (#462); the lag's length is
  [t42](t42-registry-lag-length.md).
- [t42](t42-registry-lag-length.md): no lag measured; on four `/clear`s
  the registry named the new session 44 to 642 ms before its first transcript
  event, so `cleared` stays and no guard is filed (#465). A guard would need
  `Recorded` to hold a write time and `liveness_in` to read the registry's
  `sessionSince`.
- [t39](t39-ruling-none-dash-paren-curly.md) (ruling none-dash, none-paren and
  curly quotes): `Ruling::contradicts_clause` drops a `violation` whose clause
  opens `none`/`n/a` followed by ` - …`, ` – …`, ` — …` or ` (…)`, and treats
  curly quotes like straight ones; `no` keeps its narrow form (#466).

- [t43](t43-rollup-same-second-watermark.md): the roll-up's `E <ts> <digests>`
  line names the records folded at the watermark second, so a record in a
  split second counts once across a rotation; the cap's silent truncation is
  [t44](t44-rollup-digest-cap-silent.md).

- [t46](t46-macos-runner-waits.md): 61 of 692 macOS jobs in 30 days waited
  over 5 min and 25 never got a runner (GitHub's arm64 capacity, not our load
  or timeouts); a longer allowance or a second label does not help, CI needs
  nothing, and a stalled release is [t47](t47-release-reruns-unacquired-macos.md) (#492).

## Handoff
2026-12-21: t82 closed (#585): the `pnpm-store-prune` advice names the heal script of greenrack by its absolute path (`node <greenrack>/scripts/pnpm-store-heal.mjs --check`, then the apply line), resolved as plan review resolves `repos=` names and quoted; when the script is missing it names where it looked and the `git config` line to set. Filed t88 (quote that advice path for Windows, `afk`). The flaky `lock.rs` test on the macOS runner is already t84, which names `lock.rs:116`, so nothing new was filed for it. Nothing in Not yet specified or Out of scope changed.

## Not yet specified

- Whether the resume check should also read `implement <plan> in <repo>`
  prompts, and which record a plan maps to.

## Out of scope

- Nothing.
