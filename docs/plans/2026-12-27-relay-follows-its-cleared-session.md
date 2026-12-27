---
status: done
branch: fix/clear-relay-slash-lines
repos: [greenbelay, relais]
adrs: []
plan-id: p-01MAWGYT9P7JC20CEKV49TRESQ
---
# A relay follows its cleared session

## Review panel

👉 **Decide:** none — approve if a relay log naming its successor (and settling its failures) is enough to stop duplicate sessions under autoclear.
**Changed by review:** `v: 1` token and docs for the cross-tool log; relay goes idle before the queued command; failed logs are settled by the next turn or clear.
📍 greenbelay, relais · 3 phases · 2 releases · 1 step for you · 1205 words · next: Phase 1 in greenbelay-wt-clear-relay-slash. Panel: architect, backend, lang:rust, po, tui, unix (sonnet), 2 rounds, then backend on codex's edit; codex (gpt, high).
**Verdicts:** round 2: 3 approve, 3 approve-with-changes; backend approve on the final body; 6 carried into implementation (incl. codex#2 medium); words 981 → 1205 (×1.23).
📄 Full reviews: [2026-12-27-relay-follows-its-cleared-session.reviews.md](2026-12-27-relay-follows-its-cleared-session.reviews.md)

## Picture

```
 session 4a8a451a (pid 32011)       clear-relay log 4a8a451a.jsonl
   "next: `/x …`"              ──▶  arm
   /clear: same pid, id 0459698b ─▶ clear   successor=0459698b  (new)
   /x runs as $.command.run    ──▶  submit  successor=0459698b  (new)
                                       │ (today: failure)
          relais programme watch  ◀────┘ reads a failure only:
          left_to_the_person(4a8a451a) or (0459698b)       (new)
            │ either live and attached → start nothing
            └ neither → fresh `claude -p <prompt>` (as today)
```

The picture shows one autoclear cycle: the relay now runs a slash prompt as
a command and names the session the clear left behind, and the watch asks
about that successor before it starts a duplicate.

## Context

On 2026-12-27 at 20:26 session 4a8a451a (pid 32011, the person's attached
terminal, ttys006) ended with
``safe to /clear; next: `/loop Babysit the factory's ticket order…` ``.
The clear-relay plugin cleared, then `$.prompt.submit` threw: "a text beginning
with / would run a command as the user; run one with $.command.run({ command })
(host check)". The failure was logged in
`~/.local/state/greenbelay/clear-relay/4a8a451a….jsonl`.

At 20:34 `programme watch` read that log as a stuck relay. Its
`left_to_the_person` looked 4a8a451a up in Claude Code's registry, but the clear
had given pid 32011 a new id (0459698b), and the registry keeps an old id only
when the name also changes (`formerNames`). The person's live session read as
gone, and the watch launched a headless `claude -p /loop …` (c017a77c,
`root/relay`) beside it; the live session's pending wakeup would have run the
same loop a second time.

autoclear keeps sessions under 200k by clearing them unattended, so every relay
log names an id its live process no longer carries. Two tickets, filed today:
greenbelay `follow-ups/late-buckle` and relais `follow-ups/sheer-moth`.

## Goal

A handoff prompt that starts with `/` runs as that slash command in the cleared
session. The relay log names the session the clear left behind (`successor`),
and the relais watch asks about that session before it starts a fresh one, so a
live, attached cleared session never gets a duplicate.

## Non-goals

- No change to Claude Code's registry, nor reading `formerNames` (incomplete).
- No delivery of a stuck prompt into a live session (messaging it); a live
  successor is left alone, as an attached session is today.
- No change to the 2,000-character limit, the countdown, or `/stay`.
- Whether `/loop` runs under `claude -p` is not addressed here.

## Code review

- greenbelay: backend, lang:typescript (lang:rust, unix, tui, architect left out: only the plugin's TypeScript changes; no Rust, no command-line output; the contract is reviewed on the relais side)
- relais: backend, lang:rust, architect (unix, tui left out: no flag, no output line and no exit code changes)

## Behaviour

greenbelay `plugin/clear-relay/hooks/register.ts`:
- After the clear, a prompt matching `^/([A-Za-z0-9][\w:-]*)(?:\s+([\s\S]*))?$`
  runs as `$.command.run({ command: <name>, args: <rest or ""> })`; a run that
  throws is a `submit-dropped` failure carrying the prompt. The run is queued
  until the session is idle, so the relay goes idle and writes `submit` before
  awaiting it, and a late rejection never resets a newer state: the command's
  own handoff can arm. Any other prompt is submitted with `$.prompt.submit` as before.
- A prompt whose command is `/clear`, `/reset` or `/new` is not run (it would
  clear again): failure `submit-dropped`.
- Every failure is also written with `$.ui.log`, prompt included, so it
  outlasts the 60 s toast.
- The `clear` line, the `submit` line and any failure after the clear carry
  `successor: <$.session.id() after the clear>`. Lines before the clear are
  unchanged. The log stays in the file of the session that armed.
- After any failure, the next `turn.start` or `/clear` in that process
  appends `disarm` (cause `moved-on`) to the failed log once, so the watch
  reads it as settled even after the successor is cleared again. If a turn or
  clear already happened before a late rejection, the failure and its
  `disarm` are written together, and newer relay state is never reset. Tests
  cover dispatch → turn → clear → rejection and rejection → turn → clear.
- A slash prompt's `submit` line has `named: null`.
- Every line carries `v: 1`; `docs/rules.md` documents `v` and `successor` as
  the format relais reads (ADR-0088). relais reads `successor` only at `v: 1`.

relais `greenlift-programme/src/programme/watch/roots.rs` and
`greenlift/src/cli/programme/watch/roots.rs`:
- `StuckRelay` gains `successor: Option<String>`, read from a `v: 1`
  failure line and kept only when it is a uuid
  (`watch::is_uuid`).
- `stuck_relays` drops a relay when `left_to_the_person` holds for its log's
  session or for its successor. A log with no successor behaves as today.

## Phases

- [x] Phase 1 — greenbelay: slash prompts run as commands, log names the
  successor: `plugin/clear-relay/hooks/register.ts`,
  `plugin/clear-relay/hooks/register.test.ts`, `docs/rules.md`,
  `plugin/clear-relay/.claude-plugin/plugin.json` (version bump), `CHANGELOG.md` (no `changes/`
  directory in greenbelay: a line under `## Unreleased`),
  `docs/programmes/follow-ups/late-buckle-clear-relay-runs-a-slash-next-line-as-a-command.md`
- [x] Phase 2 — relais: the stuck-relay fallback asks the successor:
  `crates/greenlift-programme/src/programme/watch/roots.rs`,
  `crates/greenlift/src/cli/programme/watch/roots.rs`,
  `crates/greenlift/tests/programme_watch.rs`, `changes/stuck-relay-successor.md`,
  `docs/programmes/follow-ups/sheer-moth-a-stuck-relay-of-a-cleared-live-session-starts-n.md`
- [x] Phase 3 — land: one PR per repository, merged with merge-when-green;
  greenbelay first (the field is additive, relais reads it when present, so
  order is not load-bearing). Each PR closes its ticket (`status = "done"`).
  Then release both (`tag-release`) and confirm the `greenlift` the tick runs
  is the new version.

### 🧑 Your steps

- `/plugin update clear-relay` — because the installed plugin copy is refreshed only by the person after the Phase 3 greenbelay release

## Decision log

- 2026-12-27 — successor id written by the relay, not read from `formerNames`,
  because the registry records an old id only on a rename (pid 96915's entry
  shows a clear at 15:49 recorded two hours later, at its rename).
- 2026-12-27 — a live successor is left alone rather than messaged, because a
  duplicate session costs more than a stalled one and the live one is the
  person's.
- 2026-12-27 — the live check used a project `/ping` prompt command instead of
  `/loop`, because `/loop` would leave scheduled wakeups in the scratch session;
  both run through the same `$.command.run` path.
- 2026-12-27 — codex#2 (`size_evidence.rs` counts a dispatched slash `submit`
  even if its run then fails) is kept deliberate: the relay did act on the
  request, a later refusal is its own `failure` line, and docs/rules.md says the
  `submit` line records the dispatch.
- 2026-12-27 — review widened the refused commands to every one that clears,
  ends or swaps the session or the sign-in (`clear`, `reset`, `new`, `exit`,
  `quit`, `resume`, `continue`, `login`, `logout`), and made relais skip, and
  say once, a relay log of a version it does not read.

## Verification

Observed before the push (2026-12-27):

- Phase 1, live: `claude --plugin-dir <worktree>/plugin/clear-relay` (installed copy disabled, temp `XDG_STATE_HOME`) in tmux; an answer ending ``next: `/ping hello` `` (a project prompt command standing in for `/loop`, which would leave wakeups behind) → the log read `arm`, `clear` with `successor` e5537bfb…, `submit`, all `v: 1`; the new session's transcript shows `/ping` run with args `hello` and the answer `pong hello`; `successor` equals `sessionId` in `~/.claude/sessions/84164.json`. A handoff within 2 minutes did not arm (`MIN_GAP_MS`, as designed); one past it relayed again from e5537bfb… with successor 4f8f545c….
- Phase 1, unit: `claude plugin test plugin/clear-relay` → 83 pass, 0 fail (73 before review fixes; review added the late-refusal, clear-before-rejection, newer-failure, stay-unregistered, held-`ui.log` cases and the wider refused set).
- Phase 2: `programme_watch` relay tests 3/3 and `greenlift-programme` roots tests pass; with the successor filter mutated away the new integration test fails (both relays start), restored after.
- Piloted: the real `4a8a451a….jsonl`, `time` set to now, through the built `greenlift programme watch --all --resume` with the kill switch and the real registry → with `v: 1` and `successor` 0459698b… (pid 32011's current id): no `would relay` line; without `successor`: `would relay 4a8a451a-…: orchestrator stopped`.

Planned:

- Phase 1, live: an interactive session with the worktree's plugin
  (`claude --plugin-dir`) ends an answer with a `/loop` handoff → the loop
  runs; `successor` equals `sessionId` in `~/.claude/sessions/<pid>.json`; the
  loop turn's own handoff arms.
- Phase 1: `claude plugin test plugin/clear-relay` with new cases: a `/loop x y`
  prompt → `command.run` called with `{command:'loop', args:'x y'}`, no
  `prompt.submit`, log `['arm','clear','submit']` with `successor: 's2'`; a
  plain prompt → `submit` line `successor: 's2'`; a refused command run →
  `failure` `submit-dropped` with `successor`; `/clear`, `/reset`, `/new`
  prompts → failure, one clear only; a handoff answered while the run is
  pending arms; after a failure, a turn (and separately a `/clear`) appends one
  `disarm` `moved-on`. Existing tests pass.
- Phase 2: `cargo test -p greenlift --test programme_watch` with new cases: a
  stuck relay whose successor is registered live with entrypoint `cli` → no
  fake run, no `relayed` line; the existing `a_stuck_relay_starts_one_fresh_session…`
  still relays (no successor). Unit test of `stuck()` reading `successor` from
  a `v: 1` failure, ignoring it without `v`, and dropping a non-uuid.
- Piloted: copy the real `4a8a451a….jsonl` into
  `$XDG_STATE_HOME/greenbelay/clear-relay/` (temp `XDG_STATE_HOME`); on its
  failure line set `time` to now in ms (older than 1 h is ignored), `v: 1` and
  `successor` to pid 32011's current `sessionId`. Run the built
  `greenlift programme watch --all --resume` with a fresh temp
  `GREENLIFT_STATE_DIR` per run holding `orchestrator/stop.json` (the kill
  switch prints `would …` and starts nothing) and the real registry → no
  `would relay 4a8a451a…`; without `successor` → `would relay 4a8a451a…`.

## Implementation review

- greenbelay implementation-review (opus): approve after Delta and confirming Delta; fixed the `fail()` flag argument, late-refusal slot overwrite, clear-before-rejection test; ~146k tokens, 77 s.
- greenbelay backend, lang:typescript (sonnet): approve; fixed refused commands (+`continue`), moves captured at failure entry, required `successor`, stay-unregistered successor; ~264k, 172 s.
- relais implementation-review (opus): approve; fixed the test that could not fail (mutation-checked), unknown `v` said once; ~152k, 76 s.
- relais backend, lang:rust, architect (sonnet): approve; unknown `v` relays nothing and says so once, feature Rule updated; deliberate: contract tested on hand-written lines, covered by the live run and pilot; ~432k, 166 s.

## Outcome

- Landed: greenbelay #664 (merge ee2d64992), greenlift #1540 (merge 045c64c7aa); tickets late-buckle and sheer-moth closed by them.
- Released: greenbelay v6.39.0 (release, crates.io, tap; clear-relay 0.5.0), greenlift v0.127.0 (release, tap formula `greenlift` 0.127.0); both release runs concluded `success`.
- The tick on this machine still runs `relais` 0.125.0 from the old `relais` formula (`relais-tick-loop` calls `relais`), so the watch fix reaches it only when the machine switches to greenlift: relais-modularise `raw-fabric` (hitl, the person's). Until then a stuck relay of a cleared live session can still start a duplicate; clear-relay 0.5.0 removes the cause seen on 2026-12-27 (a slash handoff no longer fails) once `/plugin update clear-relay` is run.
- Not met: Phase 3's last step, confirming the `greenlift` the tick runs is the new version. It is handed off to relais-modularise `raw-fabric` (the person switches this machine to greenlift), so this plan is done but the watch fix is not live on this machine yet.

<!-- panel: repos=greenbelay,relais adds=contract reviewers=architect,backend,lang:rust,po,tui,unix body-sha=19c425b15f56 -->
