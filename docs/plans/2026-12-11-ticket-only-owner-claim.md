---
status: done
branch: prog/follow-ups/t32-ticket-only-owner-claim
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t32-ticket-only-owner-claim
plan-id: p-01M9KG98AECWEYEWXQZSD5HDBQ
---
# Ticket-only owner claim, and the programme-claim observer retired

## Review panel

👉 **Decide:** none — taken by the agent (ADR-0080): the claim names the session from `CLAUDE_CODE_SESSION_ID`, as the hook does.
📍 greenbelay · 3 phases · 1 release · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet), codex.
**Changed by review:** main-checkout predicate and stderr line; docs name relais 0.108.0; the session after `/clear` (Codex).
**Verdicts:** round 2 and delta: 3 approve, 1 not resolved (unix, a decision); 9 carried; words 478 → 704 (×1.47); remove 0, merge 0 (1 rejected).

## Picture

```
 today                               after this plan
 -----                               ---------------
 relais programme claim              relais programme claim
   |-> owner claim --ticket            |-> owner claim --ticket
   |     +-> main checkout  (taken)    |     +-> ticket only
   |     +-> ticket                    |
   +-> PostToolUse observer            +-> (observer deleted)
         +-> ticket (again)
```

A driver's claim from the main checkout used to take that checkout and
record the ticket twice; after this plan it records the ticket once and
leaves the checkout free.

## Goal

1. `greenbelay owner claim --ticket <key>` run from a repository's main
   checkout records the ticket and leaves the checkout unclaimed. relais
   v0.108.0 (#785) runs that command from wherever `relais programme claim`
   runs, and a driver runs it from the main checkout, which it does not
   work in. From a linked worktree nothing changes: the worktree, then the
   ticket. `owner release --ticket` reads its targets the same way.
2. The PostToolUse observer of `relais programme claim`
   (`observe_programme_claim` in `src/hook.rs`) and its parser
   (`rules::work_owner::programme_claims`, `ProgrammeClaim`) are deleted:
   their holds-until is met, since relais 0.108.0, installed here, carries
   #785.

## Non-goals

- No new flag: the caller relais already ships passes none, and a ticket
  holder never works in the main checkout under the ticket protocol.
- `owner claim` with no `--ticket` still claims the main checkout.
- No change to how the resume check reads ticket records.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: the only output change is the help text)

## Phases

- Phase 1: ticket-only claim from the main checkout.
  `crates/greenbelay-guard/src/owner/cli.rs`: `targets` drops the worktree
  target when `--ticket` is given from a main checkout: `activity::resolve`
  gives a `Place` whose `repo_identity` is `worktree_root/.git`. A linked
  worktree or a submodule keeps today's behaviour. Claim and release then
  add one stderr line, `main checkout left as it is (ticket only)`. The HELP
  text states the rule. `tests/owner_cli.rs`: from the main checkout, exit
  0, empty stdout, that line, a ticket record and no worktree record; a
  second session can claim the checkout; release frees the ticket only.
- Phase 2: the session after a `/clear`, then the observer deleted.
  `crates/greenbelay-guard/src/owner/cli.rs`: claim and release name the
  session by a non-empty `CLAUDE_CODE_SESSION_ID` when set, keeping the
  registered ancestor's pid, start and name (the registry can still name
  the session before `/clear`); with no registered ancestor they fail as
  today. `tests/owner_cli.rs`: registry session A, environment session B:
  claim records B and release by B frees it. `src/hook.rs`: delete
  `observe_programme_claim` and its call.
  `crates/greenbelay-guard/src/rules/work_owner.rs`: delete
  `programme_claims`, `ProgrammeClaim` and their two tests.
  `tests/owner_hooks.rs` and `tests/three_sessions_one_owner.rs` claim the
  ticket through `greenbelay owner claim --ticket` instead of an observed
  PostToolUse, run from the main checkout so the hook tests cross Phase 1.
  The observer test becomes: the PostToolUse of a `relais programme claim`
  exits 0, prints nothing and writes no record, and `owner claim --ticket`
  then does. Imports left unused are removed.
- Phase 3: docs. `docs/owners.md`: the interim observer paragraph is
  replaced by relais's own call (relais 0.108.0 or later; with an older
  relais, run `greenbelay owner claim --ticket <repo>/<prog>/<id>`) and the
  main-checkout rule. `CHANGELOG.md` entry saying the same.

## Verification

| Input | Expected | Actual |
| --- | --- | --- |
| `cargo test --workspace --all-features --test owner_cli --test owner_hooks --test three_sessions_one_owner`, then `cargo test -p greenbelay-guard --all-features --lib owner` (the full suite runs in CI) | all pass | 11, 16 and 3 passed; 20 passed |
| `cargo clippy --all-targets -- -D warnings` | clean | `--workspace --all-targets --all-features`: clean |
| built binary, `owner claim --ticket x/y/z` from a scratch main checkout under a Claude session, then `owner show` and `owner show --ticket x/y/z` | exit 0, empty stdout, the stderr line; `show` exits 1; the ticket owned by this session | scratch `git init` repo, this session, scratch store: exit 0, stderr `main checkout left as it is (ticket only)` then `claimed ticket x/y/z`; `show` exits 1 (`no owner recorded`); the ticket names session b0022782, `live` |
| same, from a linked worktree | worktree and ticket both owned, no stderr line | scratch repo, `git worktree add`: `claimed worktree …/wt`, `claimed ticket x/y/z`, no other line; `show` names this session for both |
| `owner release --ticket x/y/z` from the main checkout | exit 0, ticket freed | same scratch repo: exit 0, `released ticket x/y/z`; in the test, another session's checkout record stays |
| relais 0.108.0 `relais programme claim follow-ups t32-… --dir docs/programmes/follow-ups` from the greenbelay main checkout, the built greenbelay first on PATH | ticket refreshed for this session, no checkout claim, no warning | `refreshed your claim`, exit 0, no warning; the ticket record names this session, `branch: main`, `live`; the checkout record is unchanged |
| a `relais programme claim` PostToolUse payload piped to the built `greenbelay hook` | exit 0, nothing printed, no ticket record | exit 0, empty stdout; `owner show --ticket repo/y/z2` exits 1 |

## Decision log

- 2026-12-11: ticket-only is the main-checkout default rather than a flag,
  so relais 0.108.0's call gets it without a relais release.
- 2026-12-11 (implementation): `README.md` and `docs/rules.md` also named the observer and are reworded; the main-checkout line is said once the session resolves; a malformed `CLAUDE_CODE_SESSION_ID` is said on stderr and set aside.
- 2026-12-11: the key comes from `--ticket`; the cwd fills only metadata
  (`map_dir`, `repo_identity`, `branch`), as before. The observer's journal
  lines go with it. A checkout record made by the old rule is not released
  by `release --ticket`; it lapses when its session ends or after 8 hours.

## Implementation review

- implementation-review (opus), first read without the brief: approve-with-changes; verification row 1 restated, the main-checkout line said after the session resolves, docs name the id condition, README and docs/rules.md recorded. Second read with `review-brief`: approve-with-changes; two blocking rule findings fixed (`functions.no-flag-arguments`: `Scope` replaces a bool; `names.reveal-intent`: `value` renamed), row 1 count, real-input rows, the release test checks the ticket is free. Delta: approve; low carried (an exhaustive `match` in `Scope::say`).
- code-review-backend (sonnet): approve-with-changes, then approve twice; `docs/rules.md` reworded, a malformed id said on stderr; low carried (no CLI test of that stderr line).
- code-review-language rust (sonnet): approve-with-changes, then approve twice; the line's timing and `session_from_env` fixed; lows carried (symlinked cwd test, an exhaustive `match`).
- code-review-unix (sonnet): approve-with-changes, then approve twice; timing and the malformed-id warning fixed.

## Full reviews (reference)

- backend (sonnet, 16k, 16 s): approve-with-changes. 1 high (relais minimum; docs name 0.108.0), 2 medium predicate, 3 medium verification rows, 4 medium repeat claim and other owner, 5 low stderr line, all accepted; 6 low merge Phases 1 and 2, rejected (the observer deletion stays revertable alone; withdrawn in round 2). Round 2: resolved; lows carried (submodule and no-ticket rows, code-review reason wording). Delta: resolved; lows carried (one helper, empty value test, worktree claims too).
- lang:rust (sonnet, 23k, 24 s): approve-with-changes. 1 high key from cwd vs `--dir` (decision log), 2 high predicate, 3 medium journal loss (decision log), 4 medium non-vacuous observer test, 5 medium hook tests from the main checkout, 6 low unused imports; all accepted. Round 2: approve; lows carried (release leaves another session's checkout record; 8 h confirmed as `STALE_AFTER_SECONDS`). Delta: resolved; lows carried (empty value, no ancestor).
- tui (sonnet, 17k, 16 s): approve-with-changes. 1 stderr line, 2 HELP wording, 3 release output, 4 docs name relais minimum; all accepted. Round 2: approve. Delta: approve-with-changes; medium carried (the id is used only when it is letters, digits and `-`); low carried (the name is the process's).
- unix (sonnet, 20k, 17 s): approve-with-changes. 1 stderr line and HELP, 2 old-rule release (decided: records lapse), 3 predicate, 4 verification rows, 5 hook test prints nothing; all accepted. Round 2: approve; low carried (canonicalisation: both sides come from `resolve`'s one normalisation). Delta: blocking, not resolved: a record naming the environment session while the registry still names the one before `/clear` reads `cleared`, so another session may reclaim it. Decided by the agent (ADR-0080): the deleted observer and the hook's worktree auto-claim (`caller_identity`) already record that identity; recording the registry's session instead leaves the record `cleared` from when the registry catches up until the next claim, a longer window, while this one closes by itself when the registry catches up. Reopen: change `host_session::liveness_in`.
- codex (gpt, high effort): approve-with-changes. 1 high, the session after `/clear`: applied as Phase 2's opening. 2 medium (the `CLAUDE_CODE_SESSION_ID` condition in the docs; a real relais-to-greenbelay run): the docs name the condition; carried. 3 medium (workspace-wide test and clippy): carried into the verification.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix,codex body-sha=607bed5c7150 -->
