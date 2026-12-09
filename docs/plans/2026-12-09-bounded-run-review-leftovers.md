---
status: done
branch: prog/follow-ups/t30-bounded-run-review-leftovers
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t30-bounded-run-review-leftovers
plan-id: p-01M9DB7XKTGN5011D7MBRB7GBH
---
# Bounded run review leftovers

## Review panel

👉 **Decide:** none — approve if moving the runner and narrowing two items changes no output.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5), codex (gpt-6-astra).
**Changed by review:** holds-until on the `spawning` field; `program()` private, not `pub(crate)`; a `review_brief` mapping test.
**Verdicts:** round 2 three approve, backend approve-with-changes (no new finding); codex approve-with-changes (medium, carried); words 486 → 543 (×1.12).
📄 Full reviews: [2026-12-09-bounded-run-review-leftovers.reviews.md](2026-12-09-bounded-run-review-leftovers.reviews.md)

## Picture

```
 today                               after this plan
 -----                               ---------------
 review_brief::run_bounded_for       bounded_run::run_bounded_for
   -> Result<_, GreentopoFailed>       -> Result<_, RunError>
 pin_check (gh) matches              review_brief maps it to its error;
   GreentopoFailed::NotInstalled       pin_check prints the RunError
 Slot: spawn window in prose         the window carries holds-until:
 pub enum Program, pub fn program()  Program pub(crate), program() private
```

The generic runner moves home with its own error; the rest is labels.

## Goal

Three low findings from t20's reviews (PR #425): the bounded runner's generic entry point lives beside `run_spec` with its own error type, so `pin_check` no longer reads a greentopo error for `gh`; the one spawn window `Slot` leaves open is marked `holds-until:` like its sibling; `features_block::Program` stops being public.

## Non-goals

- Any change to what a greentopo, gh or greencrag run does, its deadline, or the messages a person sees.
- Closing the spawn window itself.
- A release: the change is internal; the next release carries it.

## Code review

- greenbelay: backend, lang:rust (tui and unix left out: no output or signal behaviour changes)

## Behaviour

No observable change. `pin_check`'s error text is the same `RunError` display it printed before (it went through `GreentopoFailed::Failed(why.to_string())`).

## Design

- `bounded_run.rs` gains `pub(crate) fn run_bounded_for(program, name, dir, args, envs, limit) -> Result<RunAnswer, RunError>`: today's body without the `map_err`. It sits after `run_spec`.
- `review_brief::run_bounded` calls it and maps `RunError` to `GreentopoFailed::Failed(why.to_string())`; the old `review_brief::run_bounded_for` is deleted.
- `pin_check` imports `crate::bounded_run::run_bounded_for` and maps `Err(why)` to `Outcome::failed(why.to_string())`. The `GreentopoFailed::NotInstalled` arm goes: `run_bounded_for` never returned it, and a missing `gh` is already reported by `gh_program()` with `GH_MISSING`. The variant itself stays: `review_brief.rs` still returns and matches it.
- `Slot`'s doc comment keeps the window's description; a dateless `// holds-until:` line on the `spawning` field, beside the line-85 sibling, names it where it is set and cleared (`before_spawn` to `spawn_ended`): a handler on another thread that read `spawning` as false before a spawn began ends the process before that spawn reads `pending`, leaving the new child alive; a per-spawn handshake (the handler waiting for the spawner) would end it.
- `features_block::Program` becomes `pub(crate)` (the `pub(crate) fn features_with` takes `&Program`, so it cannot go private). `features_block::program()` becomes private: only `features()` in the same module calls it, and `review_brief` uses neither.

## Phases

- [x] Phase 1 — move, holds-until, visibility: `crates/greenbelay-process/src/bounded_run.rs`, `crates/greenbelay-process/src/review_brief.rs`, `crates/greenbelay-process/src/pin_check.rs`, `crates/greenbelay-process/src/features_block.rs`, `docs/programmes/follow-ups/t30-bounded-run-review-leftovers.md`

## Verification

- Phase 1: `cargo test -p greenbelay-process` passes; `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` exit 0; `grep -rn GreentopoFailed crates/greenbelay-process/src/pin_check.rs` prints nothing; `grep -n 'holds-until:' crates/greenbelay-process/src/bounded_run.rs` prints one more line than before, on the `spawning` field; `grep -rn 'fn run_bounded_for' crates/` prints one line, in `bounded_run.rs`; `grep -rn 'features_block::Program' crates/` outside the crate prints nothing, and `cargo build --workspace` succeeds (no other crate or re-export uses them). New `bounded_run` tests call `run_bounded_for` directly: a missing program is `RunError::Spawn`, `sleep 5` with a 200 ms limit is `RunError::Timeout`, and `echo` answers its stdout. A `review_brief` unit test pins that a `RunError::Spawn` from `run_bounded` becomes `GreentopoFailed::Failed` carrying the `RunError` Display text. `pin_check` has no CLI to pilot on its own (it runs inside `review-brief` and `plan-panel` against a real release); its failure text is `RunError`'s `Display` both before (through `GreentopoFailed::Failed(why.to_string())`) and after, which the diff shows.
  Observed: `cargo test -p greenbelay-process`: 458 lib tests pass, the four new ones among them (spawn, timeout, echo, and the `review_brief` mapping); after the review fixes the eight `bounded_run` and mapping tests pass. `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --workspace` and `cargo fmt --check` exit 0. `grep -n 'holds-until:'` prints lines 85, 88 and 274 (3, was 2; 88 is on `spawning`). `fn run_bounded_for` is found once, `bounded_run.rs:453`. `GreentopoFailed` is absent from `pin_check.rs`, and no crate outside `greenbelay-process` names `features_block::Program`. Each commit gate passed 26 to 28 checks.

## Implementation review

- implementation-review: approve-with-changes; two Deltas, code findings resolved, plan items closed here. Fixed: roomy test limits, an independent expected text, a corrected doc comment; phase ticked and results recorded here. 24k+42k, 86 s.
- backend: approve-with-changes, then Delta approve. Fixed: limits, expected text, waiver wording. 42k, 24 s.
- lang:rust: approve-with-changes, then Delta approve. Fixed: expected text, runner doc; deliberate: `.err().expect` (`RunAnswer` has no `Debug`), the timeout test's real wait (nothing to inject; commented). 51k, 25 s.
- deliberate: `CHANGELOG.md` holds an Unreleased note that the Phases list does not name. It answers Codex's carried finding (the published crate narrows two items), and listing it would change the reviewed body.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,tui,unix body-sha=8e7d8af046e5 -->
