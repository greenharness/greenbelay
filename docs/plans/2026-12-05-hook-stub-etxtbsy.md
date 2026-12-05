---
status: done
branch: prog/follow-ups/t17-hook-stub-etxtbsy-flake
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t17-hook-stub-etxtbsy-flake
plan-id: p-01M943F9VQPWFXADYC0ZPDGP8C
---
# Prime the hook stubs through write_fake

## Review panel

👉 **Decide:** none — approve if routing `amont_stub` through the shared `write_fake` ends the ETXTBSY flake.
📍 greenbelay · 1 phase · next: Phase 1 shipped. Panel: backend, lang:rust, tui, unix (sonnet). codex: skipped (ticket session).
**Changed by review:** the plan first added a yielding retry helper; the panel and the code review found `write_fake` already does it, so the helper is gone.
**Verdicts:** plan round 1 4 approve-with-changes, round 2 4 approve, on the helper design; the Goal changed afterwards (carried, not re-reviewed); remove 0, merge 0.
📄 Full reviews: [2026-12-05-hook-stub-etxtbsy.reviews.md](2026-12-05-hook-stub-etxtbsy.reviews.md)

## Picture

```
 today                               after this plan
 -----                               ---------------
 amont_stub: write, chmod, exec      amont_stub --> common::write_fake
 sibling forks, holds the fd           write, chmod, prime
 exec --> ETXTBSY, test fails          exec --> ETXTBSY --> retry (<= 10 s)
                                       fork execs, fd closes --> exec passes
```

The stub is written by the helper five other test files already use, which
retries the priming exec while the kernel says the file is busy.

## Goal

`tests/hook.rs` `amont_stub` writes a script and execs it once. A sibling
test's fork can hold the write handle open, so that exec fails with ETXTBSY
(seen once on ubuntu-latest). Write-then-rename does not fix it: the child
holds the same inode open. `tests/common`'s `write_fake` already writes,
primes and retries errno 26 for up to 10 s; `amont_stub` now calls it
instead of keeping its own unretried copy.

## Non-goals

- Production code, `tests/common`, and the other stub writers in
  `tests/hook.rs` (unprimed, or primed with the result ignored).
- Any new wait of its own: the retry is `write_fake`'s existing bounded one (20 ms back-off, 10 s deadline), shared with five other test files.

## Behaviour

- `amont_stub` writes each stub through `common::write_fake`, which primes it
  and retries ETXTBSY (errno 26); `tests/hook.rs` gains `mod common;`.
- The stub gains the helper's guard line (`FAKE_PRIME=1` exits 0 at once);
  the hook's own calls leave it unset, so the stub answers `--version` as before.

## Verification

- `cargo test --test hook` passes, and 20 runs at `--test-threads=16` on
  macOS (Darwin) passed, 0 failures. The race is rare and was seen only on
  Linux, so ubuntu CI is the real check; the retry is the existing shared
  mechanism, not new code.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: no output change)

## Phases

- [x] Phase 1 — route `amont_stub` through `write_fake`: `tests/hook.rs`, and the ticket's Resolution in `docs/programmes/follow-ups/t17-hook-stub-etxtbsy-flake.md`

## Implementation review

- implementation-review (opus), first tree: approve-with-changes, a weak name `n` in a helper since deleted.
- code-review backend (sonnet), first tree: the helper duplicated `common::write_fake`; fixed by calling it. Other stub writers stay out of scope: deliberate, one ticket, one exec.
- lang:rust, unix: low findings only; the plan text now matches the code.
- Final tree: implementation-review approve-with-changes (its blocking finding, a plan still describing the deleted helper, fixed in the plan); backend approve-with-changes (the other stub writers in `tests/hook.rs`: deliberate, named in the ticket Resolution as a follow-up); lang:rust approve-with-changes, unix approve (low, plan text, fixed).

<!-- panel: repos=greenbelay -->
