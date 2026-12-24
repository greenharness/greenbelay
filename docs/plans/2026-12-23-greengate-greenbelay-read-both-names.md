---
status: active
branch: prog/relais-modularise/pale-glen-greengate-and-greenbelay-read-both-names
canonical: relais:docs/plans/2026-12-23-greengate-greenbelay-read-both-names.md
ticket: relais:relais-modularise/pale-glen-greengate-and-greenbelay-read-both-names
canonical-plan-id: p-01MAJF2N1JE56AZV7PCQJ9MGW8
---

# greengate and greenbelay read both names

Pointer: the plan is in relais. This repository's slice: phase 2, then its release (phase 3).

## Code review
- greenbelay: backend, lang:rust (unix, tui left out: advice text echoes the command's own spelling; architect: no new module)

## Verification

| Input | Expected | Actual |
|---|---|---|
| each census name in the greenlift spelling, `cargo test --workspace --features test-hooks` | same verdict as relais | every test binary passed; `--test worktree` 38 passed (run attached: its signal tests cannot run detached) |
| `cargo clippy --workspace --all-targets --features test-hooks -- -D warnings` | clean | rc=0 |

## Decision log

- The decisions pack refresh rides this branch
  (`guidance.generated-block-rides-the-change`).
- The plan-root locator also finds a renamed checkout, so `canonical:
  relais:<path>` resolves after the rename.
- decided-by: agent (ADR-0080): a `greenlift` checkout under the plan root wins
  over a configured `plan-review.relais.path`, as "greenlift wins" says; no
  machine sets that key.

## Implementation review

- implementation-review (opus): approve-with-changes, read errors, `canonical:`, decision line fixed; Delta found one test gap, fixed; confirming Delta approve. 166k+49k+47k.
- backend (sonnet): approve-with-changes ×3; `.git` lookup and read errors fixed; deliberate: configured path outranked (above). 97k+29k+27k.
- lang:rust (sonnet): approve-with-changes, enum and helper fixed; Delta approve. 69k+17k.
