---
status: done
branch: prog/follow-ups/t22-programme-module-tidy
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t22-programme-module-tidy
plan-id: p-01M99PD2AQPV99XWNQKD1RHB2Y
---
# Programme module tidy

## Review panel

👉 **Decide:** none — approve if a late-exiting map-read child becoming a miss is acceptable.
📍 greenbelay · 1 phase · next: implement, review, land, patch release. Panel: backend, lang:rust, unix, tui (sonnet-5-5).
**Changed by review:** `wait_by` helper tested directly; `try_wait` first, 5 ms poll; early return before spawn.
**Verdicts:** round 1 four approve-with-changes (one high); round 2 unix approve, three approve-with-changes, all low; 3 carried; words 372 → 464 (×1.25); remove 0, merge 0.

Carried into implementation: the Goal says "no change to what the gate decides" yet a late-exiting child is now a miss (the Design and the CHANGELOG say so); the `wait_by` test kills and reaps its `sleep` through `Reaped`; tests assert a message when `git` is missing.

## Picture

```
 today                          after this plan
 -----                          ---------------
 preview <--imports--> programme    preview --> programme
    (git, checkout_names,              \          /
     first_plan live in preview)        `-> repo_read <-'
 map_git: read within deadline,     map_git: read AND wait within
          then wait() blocks                 the deadline (try_wait)
```

A map read used to import its helpers back from the module that imports it and could block on the child's exit; after this plan the imports run one way and the whole read ends at the shared deadline.

## Goal

Three non-blocking findings from the 6.26.0 programme-pass reviews (PR #403), fixed with one deliberate change to what the gate decides (a map-read child that exits after the shared deadline is now a miss, as a read timeout already is): the `programme` and `preview` modules stop importing each other; the wait on the map-read child is bounded by the shared deadline; an expired deadline is covered by a test.

## Non-goals

- Any change to the pass, hold or journal behaviour of the preview gate.
- Moving other `preview` helpers, or `git` itself (`greenbelay_guard::git::stdout_in`).

## Design

- A new module `crates/greenbelay-process/src/repo_read.rs` holds `git`, `checkout_names` and `first_plan`, moved verbatim (still `pub(crate)`), with their doc comments. `preview.rs` and `programme.rs` both import them from it, so the dependency runs one way: `preview` uses `programme`, and both use `repo_read`.
- `preview.rs` keeps a non-test `use crate::repo_read::{checkout_names, first_plan, git}` (its tests reach them through `use super::*`); `lib.rs` gains a private `mod repo_read;`. `repo_read` is a leaf: it imports neither `preview` nor `programme`.
- The bounded wait is a helper `wait_by(child, deadline) -> Option<ExitStatus>` called by `map_git` after the read: `try_wait` first (so an exited child is never a miss), then the deadline check, then a sleep of min(5 ms, time left); `Err` or no exit by the deadline is a miss, and `Reaped` kills and reaps as on every other exit. A child that closed stdout but exits late now gives a miss, as a read timeout already does.
- `map_git` returns `None` before spawning when `Instant::now() >= deadline`.
- Tests: `wait_by` with a real `sleep 5` child and a ~50 ms deadline returns `None` well under 5 s; an already-exited child returns `Some` even past the deadline. `map_git` on a temp repository (`git init`, one commit) with a past deadline (`Instant::now().checked_sub(1 s).unwrap_or_else(Instant::now)`) returns `None`, and with a live deadline `rev-parse HEAD` returns `Some`.

## Phases

- [x] Phase 1 — `crates/greenbelay-process/src/repo_read.rs`, `crates/greenbelay-process/src/preview.rs`, `crates/greenbelay-process/src/programme.rs`, `crates/greenbelay-process/src/lib.rs`, `CHANGELOG.md`

## Verification

- `cargo test -p greenbelay-process` and `cargo test --test preview` pass unchanged (behaviour is the same), plus the new deadline test.
- `cargo clippy --workspace -- -D warnings` and `cargo fmt --check` clean.
  Observed: `cargo test -p greenbelay-process programme` 16 passed (the four new tests among them); `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` exit 0; the commit gate (`cargo test --workspace --locked` among 28 checks) passed on the first commit and again on the fix.
- `grep "crate::preview" crates/greenbelay-process/src/programme.rs` and `grep "crate::programme\|crate::preview" crates/greenbelay-process/src/repo_read.rs` find nothing.
  Observed: both greps print nothing.

## Implementation review

- Round 1: implementation-review approve-with-changes (blocking `let _` reasons, high git env scrub in the test helper); backend approve-with-changes; lang:rust approve-with-changes; unix approve. All fixed.
- Delta: implementation-review, backend, lang:rust approve; unix kept its round-1 pass. Plan line on `mod repo_read` corrected.
- deliberate: the `map_git` past-deadline test also passes without the early return; the `wait_by` tests are the ones that fail without the bounded wait.

## Code review

- greenbelay: backend, lang:rust, unix (architect left out: the move is mechanical and the cycle it removes is the finding; tui left out: no output change)

Your steps: none.


<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,unix,tui body-sha=3e4f9b4c3d53 -->
