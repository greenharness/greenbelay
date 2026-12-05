---
status: done
branch: prog/follow-ups/t17-hook-stub-etxtbsy-flake
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t17-hook-stub-etxtbsy-flake
plan-id: p-01M943F9VQPWFXADYC0ZPDGP8C
---
# Retry the hook stub's priming exec on ETXTBSY

## Review panel

👉 **Decide:** none — approve if a yielding retry on errno 26, bounded by a 10 s deadline, ends the flake.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet). codex: skipped (ticket session).
**Changed by review:** closure-seam test; 10 s deadline instead of a count cap; naming panic; Verification section.
**Verdicts:** round 1 4 approve-with-changes, round 2 4 approve; 3 carried; words 215 → 367 (×1.71); remove 0, merge 0.
📄 Full reviews: [2026-12-05-hook-stub-etxtbsy.reviews.md](2026-12-05-hook-stub-etxtbsy.reviews.md)

## Picture

```
 today                               after this plan
 -----                               ---------------
 write stub (fd open)                write stub (fd open)
 sibling forks, inherits fd          sibling forks, inherits fd
 exec stub --> ETXTBSY, test fails   exec stub --> ETXTBSY --> yield, retry
                                     fork execs, fd closes --> exec passes
```

The priming exec of the written stub retries while the kernel says the
file is busy, so a sibling test's fork cannot fail it.

## Goal

`tests/hook.rs` `amont_stub` writes a script and execs it once. A sibling
test's fork can hold the write handle open, so that exec fails with ETXTBSY
(seen once on ubuntu-latest). Write-then-rename does not fix it: the child
holds the same inode open. The priming exec retries on ETXTBSY, yielding,
until the fork has exec'd. Each test has its own stub directory (`home()` is
per test thread), so later execs see a closed handle.

## Non-goals

- Production code, other tests (including the unchecked stub exec later in `tests/hook.rs`), any sleep (tests.no-real-waits).

## Verification

- `a_busy_stub_is_retried_and_other_errors_are_not` (closure: errno 26 x3 then Ok → 4 calls and Ok; other error → panics after 1 call), then `cargo test --test hook` looped (20 runs, `--test-threads=16`): expect 0 failures. The race is rare, so the loop is statistical evidence only; the closure test is the deterministic one.
- Result: the closure test passes; `cargo test --test hook -- --test-threads=16` ran 20 times on macOS (Darwin): 20 passes, 0 failures. Not run on Linux, where the race was seen; ubuntu CI is that check.


## Code review

- greenbelay: backend, lang:rust, unix (tui left out: no output change)

## Behaviour

- `run_stub_retrying_etxtbsy(stub)` in `tests/hook.rs` runs the stub through
  `retry_etxtbsy(run)`, which retries on errno 26 (`raw_os_error() == Some(26)`,
  ETXTBSY on Linux and macOS) with `yield_now` until a 10 s `Instant` deadline (no sleep). The deadline is
  a safety bound far above a fork-to-exec gap; exhausting it panics naming the
  stub, the last io error, the attempt count and the elapsed time. Any other error panics as before.
- A unix test passes `retry_etxtbsy` a closure that fails with errno 26 three
  times then succeeds, and asserts four calls and success; a second closure
  failing with another error panics after exactly one call. Removing the retry arm fails it.

## Phases

- [x] Phase 1 — the retry helper: `tests/hook.rs` (helper and its test), and the ticket's Resolution in `docs/programmes/follow-ups/t17-hook-stub-etxtbsy-flake.md`

<!-- panel: repos=greenbelay -->
