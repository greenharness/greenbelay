+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Wire `greenbelay change-cause` into a gate, with a monthly recount

## Question

t86 (PR #594) added `greenbelay change-cause`, which refuses a `fix` to a harness part that names no `Cause:`/`Target:` and no `Exempt: <reason>`. It is not wired into any gate: `docs/change-cause.md` (## Wiring bar) holds it back while more than a fifth of its refusals are false positives on a sampled read. The hand read of t86's 31 refusals found 2 false positives (6%), under the bar.

Confirm the share on a fresh sample, then wire the check into a push gate or CI, and add the monthly adherence recount (`--base`) with a count of refused, exempt and named verdicts.

## Look at

- `crates/greenbelay-process/src/change_cause.rs`, `docs/change-cause.md` (## Outcome, ## Wiring bar).
- `tests/change_cause.rs` over `tests/fixtures/change-cause/fix-prs.json`.
- `docs/plans/2026-12-21-harness-change-names-cause.md`.

## Answer looks like

The false-positive share on a fresh sample of harness `fix` PRs, stated. When it is under a fifth: the check runs in a named push gate or CI job and refuses a harness `fix` PR that names neither the lines nor an exemption, and a monthly recount reports the refused, exempt and named counts. When it is a fifth or more: the rule is narrowed until it is under, and `docs/change-cause.md` says what changed.
