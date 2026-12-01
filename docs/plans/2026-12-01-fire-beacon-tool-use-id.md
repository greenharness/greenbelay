---
status: done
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
  second-call bullet; a nested scope restores), and one subprocess `greenbelay hook`
  case in `tests/beacons.rs` with a PreToolUse payload that asserts the
  spooled id and that stdout, stderr and exit code equal those of the same
  run without `tool_use_id`; one commit
- [x] Phase 3 — docs and changelog: `CHANGELOG.md`, `docs/configuration.md`
  where it describes the beacon fields, including that an id outside 1 to
  128 bytes of `[A-Za-z0-9_-]` is written as `null`; one commit

## Verification
- Phase 1, relais run-6618a40ae4ffa-4f1f (accepted): fmt, clippy and cargo-test checks exit 0, 3 of 3 criteria met.
- Phase 2: `greenbelay quiet -- cargo test --locked --test beacons` → 24 passed (id carried, null after the scope, 129-byte and quote or newline ids give null with the line spooled, 128-byte id one valid line under 4096, hook with and without an id has equal stdout, stderr and exit code); `-p greenbelay-guard beacon` → ok (scope restore, nested invalid id, `catch_unwind`); `fire_line_writes_null_for_an_id_the_scope_would_refuse` → ok. The `decide`-twice test in `src/hook.rs` was removed after review (Decision log); the subprocess case covers `decide`.
- Piloted 2026-12-01, `target/debug/greenbelay hook` with the beacon env on and a scratch config dir: a PreToolUse payload with `tool_use_id` `toolu_PILOT1` spooled `"tool_use_id":"toolu_PILOT1"`; the SessionStart payload run after it spooled `harness.load` with `null`.

## Decision log
- 2026-12-01 — the gain is worth the plumbing, because the plumbing is one
  guard and two lines, with no journal-format change.

- 2026-12-01 — the `src/hook.rs` test calling `decide` twice was removed after
  review: it ran a real SessionStart against the real home, and passed even
  with no scope. The subprocess case in `tests/beacons.rs` covers that path.
- 2026-12-01 — an invalid inner id enters a scope with no id, hiding the
  outer one: a call with an unusable id must not inherit another call's id.
- 2026-12-01 — the `relais.toml` wall-budget raise left this branch for a PR
  of its own (implementation review, out of the plan's scope).
- 2026-12-01 — a rejected id degrades silently to `null` (quiet by default, no
  new output); `docs/configuration.md` states the rule.

## Implementation review
- implementation-review (opus): approve after two deltas; fixed relais.toml scope, plan claims, a same-line `let _` reason, `pub(crate)`; 115k tok, 116 s.
- backend (sonnet): approve; weak `decide` test removed (it touched the real home); silent `null` deliberate; 49k tok, 26 s.
- lang:rust (sonnet): approve; `enter(Option<&str>)`, `fire_line` validates, `try_with` in `Drop`; newtype deliberate: not needed; 53k tok, 24 s.
- unix, tui (sonnet): approve; consent docs list the id; "A beacon never holds" wording; 51k + 53k tok, 28 s + 20 s.

## Outcome
Shipped in three commits: the scope guard and wiring, the tests, and the docs and changelog. The pre-commit gate ran the full suite on each. Round-2 carried findings were done in Phase 2 (nested invalid scope, `catch_unwind`, same-env subprocess case). Surprise: relais verify timed out twice behind the heavy_local queue; the `relais.toml` budget raise for that goes in its own PR.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=e1b038a584f7 -->
