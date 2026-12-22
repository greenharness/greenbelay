+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: change-cause runs on every greenbelay PR from the released 6.37.0 binary; a monthly recount reports the verdicts.

decided-by: agent (ADR-0080); reopen: set status = "open" in docs/programmes/follow-ups/t91-wire-change-cause-check.md.

- False positives on the `fix` PRs t86 never read: 1 of 52 (2%), under one
  fifth; 7 of 52 (13%) when only an edit inside the harness path counts
  (`docs/change-cause.md`).
- Wired as CI job `change-cause` (`.github/workflows/change-cause.yaml`), not a
  push gate: a push carries no PR title or body. It builds nothing (ADR-0111).
- Recount: `.github/workflows/change-cause-recount.yaml`, monthly.
- Release v6.37.0 (PR #604). Plan:
  `docs/plans/2026-12-22-wire-change-cause-check.md`.
