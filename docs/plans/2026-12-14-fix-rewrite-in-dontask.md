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
  with the note and the full corrected input ("Send the call again with this input"). `allow` is rejected: it
  would run a command the person's rules did not allow.
- A headless `-p` run is not told apart: the payload carries only
  `permission_mode`, the mode its flags set, so it keeps `ask`.

## Change

- `crates/greenbelay-guard/src/decision.rs`: `Refuse` variant, emitted as deny; `src/hook.rs` journals a refused fix as `fix-dropped` (Agent: deny) so the stance default does not count it as fixed.
- Tests in `tests/hook.rs` for Bash and Agent in `dontAsk`.

## Verification

- `cargo test` on the new tests and `only_bypass_mode_allows_a_rewrite`.

- Observed: `a_fix_refuses_with_its_reason_in_dont_ask` and `a_fixed_agent_launch_refuses_in_dont_ask` pass: `deny`, no `updatedInput`.

## Implementation review

- Round 1 (opus): approve-with-changes; journal outcome, Agent test note check and full input in the reason fixed; `as_str` arm kept deliberate (exhaustive match).
- Delta (opus): approve-with-changes; plan updated. `deliberate:` no journal-outcome test and no "with this input" assertion (journal read is not exposed to the hook tests), `clamp` still cuts a 10,000-character input, which a refusal reason already did.
