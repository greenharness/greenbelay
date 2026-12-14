---
status: done
branch: prog/follow-ups/t48-fix-rewrite-in-dontask
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t48-fix-rewrite-in-dontask
plan-id: p-t48-fix-rewrite-in-dontask
---
# A fix rewrite in dontAsk is a refusal

## Goal

A `fix`-stance rewrite sent as `ask` is refused without a reason where no
prompt can be answered. In `dontAsk` it becomes a `deny` carrying the fix note.

## Decisions

- `RewritePermission::for_mode("dontAsk")` is `Refuse`, emitted as `deny`
  with the note and "send it again as corrected". `allow` is rejected: it
  would run a command the person's rules did not allow.
- A headless `-p` run is not told apart: the payload carries only
  `permission_mode`, the mode its flags set, so it keeps `ask`.

## Change

- `crates/greenbelay-guard/src/decision.rs`: `Refuse` variant, emitted as deny.
- Tests in `tests/hook.rs` for Bash and Agent in `dontAsk`.

## Verification

- `cargo test` on the new tests and `only_bypass_mode_allows_a_rewrite`.

- Observed: `a_fix_refuses_with_its_reason_in_dont_ask` and `a_fixed_agent_launch_refuses_in_dont_ask` pass: `deny`, no `updatedInput`.
