---
status: active
branch: prog/blue-factory/t40-beacon-fire-tool-use-id
repos: [greenbelay]
adrs: [ADR-0090]
ticket: blue-factory:blue-factory/t40-beacon-fire-tool-use-id
plan-id: p-01M8QCMXYZ96HCDF1JEN0QY4S0
---
# Fire beacon carries tool_use_id

## Review panel
👉 **Decide:** none — approve if one thread-local guard carrying a validated id into `fire` is the bet.
📍 greenbelay · 3 phases · 1 PR · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5).
**Changed by review:** id limited to 1–128 bytes of `[A-Za-z0-9_-]`; `Drop` restores the previous value; tests split across crates.
**Verdicts:** round 2 on the final body: 2 approve, 2 approve-with-changes carried; 5 carried; words 426 → 636 (×1.49, fixes to unverifiable statements); remove 0, merge 0 (merge of Phases 1 and 2 rejected).
📄 Full reviews: [reviews](2026-12-01-fire-beacon-tool-use-id.reviews.md)

## Goal
A `harness.fire` beacon from a tool-call hook (PreToolUse, PostToolUse and
the like) carries that call's `tool_use_id`, so the central join to Claude
Code's events is per call, not per session (ADR-0090 joins on both). Today
`beacon::common_fields` writes `"tool_use_id":null` because `journal::Entry`
has no such field. Ticket: blue-factory t40.

## Non-goals
- No change to `journal::Entry`, the journal line format, or its 29+ record
  call sites in `src/hook.rs`.
- No move of the emit point: the beacon still follows the journal write in
  `journal::record_in_with`.
- `harness.load` stays `null` (the schema pins it).
- No change to the beacon schema: `harness.fire` already allows a string
  (`minLength 1`).
- No new stdout or stderr output and no exit-code change: a dropped id
  degrades silently to `null`.

## Code review
- greenbelay: backend, lang:rust, unix, tui

## Behaviour
- A new `beacon::CallScope` guard (thread-local `Option<String>`).
  `CallScope::enter(id)` sets it; `Drop` restores the previous value (`None`
  at the top level), so every exit path of the hook, including an unwinding
  panic, leaves it cleared.
- `hook::decide` reads `tool_use_id` from the payload next to the
  `session_id` it already reads, and holds a `CallScope` bound as
  `let _scope` (never `let _ =`, which drops at once) for the rest of the
  call. `CallScope` is `#[must_use]`. `CallScope::enter` validates: an id
  that is not 1 to 128 bytes of `[A-Za-z0-9_-]` enters no scope. The limit is
  ours (the schema pins only `minLength 1`); the charset means JSON escaping
  cannot grow the line toward `MAX_FIRE_LINE_BYTES`, which drops a whole
  beacon. A nested `enter` restores the previous value on drop.
- `beacon::fire` reads the scope; `fire_line` takes `tool_use_id:
  Option<&str>` and writes it as a JSON string, else `null`.
- Two successive `decide` calls in one process (the tests do this) share no
  context: the second starts from `None` even when the first panicked.
- A fire from a SessionStart payload, or any payload without a
  `tool_use_id`, still carries `null`.
- Plumbing is a thread-local, not the `OnceLock` of `shadow::enter_session`,
  because that cannot be cleared and this id must reset. The hook is
  single-threaded at every `journal::record`; a record from another thread
  would see `null`, which is the safe direction.

## Phases
- [x] Phase 1 — scope guard and wiring: `crates/greenbelay-guard/src/beacon.rs`,
  `src/hook.rs`; `CallScope` is `pub` and reachable from `tests/beacons.rs`
  (else those cases become unit tests); one commit
- [x] Phase 2 — tests: `tests/beacons.rs` (`CallScope::enter` plus
  `journal::record_in_with`: the id is carried; null after the guard drops;
  129-byte and quote or newline ids give null with the beacon still spooled;
  a 128-byte id keeps one valid JSON line under the cap), unit tests in
  `beacon.rs` (guard clears on drop and on panic, which proves the
  second-call bullet; a nested scope restores), a `#[cfg(test)]` test in
  `src/hook.rs` calling `decide` twice, and one subprocess `greenbelay hook`
  case in `tests/beacons.rs` with a PreToolUse payload that asserts the
  spooled id and that stdout, stderr and exit code equal those of the same
  run without `tool_use_id`; one commit
- [ ] Phase 3 — docs and changelog: `CHANGELOG.md`, `docs/configuration.md`
  where it describes the beacon fields, including that an id outside 1 to
  128 bytes of `[A-Za-z0-9_-]` is written as `null`; one commit

## Verification
- `cargo test --locked --test beacons`: a payload with `tool_use_id:
  "toolu_1"` → the spooled line has `"tool_use_id":"toolu_1"`; with `""`
  → `null`; a SessionStart fire after it in the same process → `null`.
  The hook's stdout, stderr and exit code are unchanged.
- `greenbelay hook` fed a PreToolUse payload with `tool_use_id` and a
  firing command, with the beacon env on and a scratch data dir: the spooled
  line has `"tool_use_id":"<id>"`; the same with a SessionStart payload
  has `null`.

## Decision log
- 2026-12-01 — the gain is worth the plumbing, because the plumbing is one
  guard and two lines, with no journal-format change.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=e1b038a584f7 -->
