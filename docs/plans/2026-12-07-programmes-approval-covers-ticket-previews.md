---
canonical: decisions:docs/plans/2026-12-07-programmes-approval-covers-ticket-previews.md
canonical-plan-id: p-01M9943DWX3ZP81DZ29MFWXGW3
phases: [2]
status: done
---
Part of [A programme's approval covers its tickets' previews](https://github.com/fredericrous/decisions/blob/main/docs/plans/2026-12-07-programmes-approval-covers-ticket-previews.md)
(ADR-0098). This repository carries Phase 2: the push-preview gate passes a
UI push whose landed plan names an open ticket of an approved or standing
programme map, and journals it `programme`.

## Code review
- greenbelay: backend, lang:rust, architect, unix (tui left out: one stderr hold line and one journal word, both asserted by tests; architect for reading another repository's map format; unix for the git child environment and path validation)

## Implementation review
- Round 1 (implementation-review opus; backend, lang:rust, architect, unix sonnet): all approve-with-changes. Fixed: banner comments, `b` → `bytes`, a CRLF/BOM map read as legacy (now held), map-repository reads hardened (seven `GIT_*` removed, one shared 10 s deadline, child reaped), map read once as a sha, exit 0 asserted on a pass, `map_status` and parser-rejection unit tests, the trust note, the block moved to `programme.rs`, `pause` keeps the pass (tested).
- Delta: implementation-review, backend, lang:rust and unix approve; architect approve-with-changes.
- deliberate: `programme` imports `git`, `checkout_names` and `first_plan` from `preview` (a module cycle inside one crate, architect delta medium). Moving them to a shared module is a refactor with no behaviour change; left for the next change that touches them.
- deliberate: `Ok(None)` when a ticket is named but the pushed repository has no default base: no plan can be found without it, and the approval path decides as before.
- carried: `Cause` keeps two `String` fields (only printed); the `wait()` after a successful read is not under the deadline (the `Reaped` guard covers every other exit).

## Verification
- `greenbelay quiet -- cargo test --test preview` → expected all pass, the new pass/hold cases among them → actual 93 passed, 0 failed.
- The commit gate (fmt, clippy `-D warnings`, `cargo test --workspace`) → expected 28 checks pass → actual 28 passed on 2c393eda.
- Covered by tests through the real hook: approved, standing, legacy, sibling-checkout and worktree-elsewhere maps pass with exit 0 and a `programme` journal line; proposed, abandoned, done, CRLF proposed, missing map or ticket, closed/out-of-scope/unknown ticket status, malformed and traversal keys, a `repos` miss, a missing sibling and a mixed push in both orders are held with their `cause:` line.
