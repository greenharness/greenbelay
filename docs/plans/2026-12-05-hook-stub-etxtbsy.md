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
holds the same inode open. `tests/common`'s `write_fake` already writes,
primes and retries errno 26 for up to 10 s, and five other test files use
it; `amont_stub` now calls it instead of keeping its own unretried copy.

## Non-goals

- Production code, other tests (including the unchecked stub exec later in `tests/hook.rs`), any sleep (tests.no-real-waits).

## Verification

- `cargo test --test hook` passes, and looped 20 times at `--test-threads=16`.
  The race is rare and was seen only on Linux, so the loop is statistical
  evidence, and ubuntu CI is the real check; `write_fake`'s retry is the
  existing, shared mechanism.
- Result: `cargo test --test hook` passed, and 20 runs at `--test-threads=16` on macOS (Darwin) passed, 0 failures. Not run on Linux, where the race was seen; ubuntu CI is that check.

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

- [x] Phase 1 — the retry helper: `tests/hook.rs`, and the ticket's Resolution in `docs/programmes/follow-ups/t17-hook-stub-etxtbsy-flake.md`

## Implementation review

- implementation-review (opus), round 1 on the first helper: approve-with-changes; a weak name `n`, fixed. Superseded by the switch below.
- code-review backend (sonnet): the helper duplicated `common::write_fake`; fixed at the locus by calling it, and the helper and its test are gone. Other stub writers in `tests/hook.rs` kept out of scope: deliberate, one ticket, one exec.
- lang:rust, unix: approve; the low findings (a magic 26, a double `Path::new`) went with the deleted helper.
- The plan changed after the panel (the Goal and Behaviour now say `write_fake`): carried, not re-reviewed.


<!-- panel: repos=greenbelay -->
