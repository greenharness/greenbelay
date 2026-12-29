---
status: done
branch: prog/follow-ups/f426-greenbelay-preview-reads-ticket-at-pushed-commit
repos: [greenbelay]
adrs: [ADR-0098]
ticket: decisions:follow-ups/f426-greenbelay-preview-reads-ticket-at-pushed-commit
plan-id: p-01MB1GMTK588MQV16D90W2H1HF
---
# Preview reads pushed ticket

## Review panel

👉 **Decide:** none — approve if a late `ticket:` should count as one written first.
**Changed by review:** explicit absent-path remedy; runnable remedy commands; both remedies followed in tests.
📍 greenbelay · 1 phase · 661 words · next: implement Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-6), codex.
**Verdicts:** 4 approve-with-changes, codex approve-with-changes; carried 4 and 1 from codex; words 536 → 661 (×1.23).

## Picture

```
branch: [add plan] -- [code] -- [plan gains `ticket:`] <- pushed commit
            |                            |
            | which plan: first added    | `ticket:`: read here (new)
            | `## Preview`: read here    +--> ticket and map checks
            +--- (unchanged)                  (unchanged)
```

Only the `ticket:` read moves to the pushed commit.

## Goal

A plan that gains `ticket:` in a commit after the one that added it is judged by that ticket. Today `programme_of` reads the plan as first added, so the push falls to the person-approval path and the branch must rewrite its history.

## Non-goals

- `plan_declares` (the `## Preview` evidence line and the browser-check declaration) keeps reading the plan at its first add, on purpose: the person approved that copy, and a section added later must not count. The ticket key has no approval behind it.
- Which plan is chosen does not change: the first one the branch adds since the merge-base.
- The ticket checks (open, `repos` lists the pushed repository, map approved, standing or legacy) do not change.
- ADR-0098 is not reworded: "the branch's landed plan names" already reads as the pushed plan.
- The ticket's other part, mockup artboards counted as interface, already shipped (`cfb06f068`, v6.32.0). It is only checked here.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: one remedy's wording, no layout)

## Behaviour

`programme_of` picks the first-added plan as before and reads `<pushed commit>:<path>`.

| Pushed copy of that plan | Result |
|---|---|
| names an open ticket (added at any commit) | `programme` pass |
| names a closed or otherwise rejected ticket | held, same cause as today |
| no `ticket:`, or the line was removed later | no ticket |
| path absent (deleted or renamed) | no ticket |

On a `prog/<slug>/<id>` branch with no ticket, the remedy follows the same read:

- plan present without `ticket:`: add the line to it, commit, land. No fixup, rebase or `--force-with-lease`. It prints one command per line, runnable with no editor: `git add <path>`, then `git commit -m 'docs(plan): name the ticket' -- <path>`, `<path>` quoted by `shell_word`.
- plan path absent at the pushed commit: the cause names the path. The remedy prints `git checkout <adding sha> -- <path>`, says to add the `ticket:` line if missing, then `git add` and `git commit -m`. A new plan file would not be the first one. Absence is probed with `git ls-tree <pushed commit> -- <path>` (success, empty output); a failed probe prints no ticket remedy, as today.

## Phases

- [x] Phase 1 — read the ticket at the pushed commit, align the drive remedy and its tests, note it: `crates/greenbelay-process/src/programme.rs`, `crates/greenbelay-process/src/preview.rs` (doc comments only), `tests/preview.rs`, `CHANGELOG.md`

## Verification

- A branch whose plan commit has no `ticket:` and a later commit adds one: the push passes, journalled `programme`.
- The later commit names a closed ticket: held with `has status `closed`, not open`.
- The plan is deleted after naming the ticket: held, no `programme` line.
- Each drive remedy (no `ticket:`, path absent), its printed commands run with no editor and stdin closed, then covers the push.
- The existing test asserting `--fixup` and that a later `ticket:` does not count is rewritten: no `--fixup`, no `--force-with-lease`.
- A later commit removes the `ticket:` line: held with the add-the-line remedy.
- The new tests fail with the old read restored.
- `cargo test` and `cargo clippy --all-targets -- -D warnings` pass.
- kb-vision `feat/triage-inbox` (2a87178): the installed push-preview hook, fed `git push origin feat/triage-inbox`, raises no finding, with the installed `greenbelay --version` (6.32.0 or later) and the diff listing the artboard files both recorded. Nothing is pushed: the triage-inbox map marks that branch superseded.

## Decision log

- 2026-12-29 — the evidence read stays at the first add while the ticket read moves, because only the former is bound to the person's approval (decided-by: agent, ADR-0080).

## Observed

All on the final code tree (`9b6d114ddc7a`), 2026-12-29.

| Verification entry | Run | Observed |
|---|---|---|
| late `ticket:` covers; closed ticket holds; deleted plan holds; remedies followed cover; removed line | `cargo test --locked --workspace --all-features` | passed, 972.9 s |
| new tests fail with the old read | `programme_of` temporarily reading `{added}:{path}` (the worker's report) | six new tests failed |
| clippy | `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | passed |
| kb-vision `feat/triage-inbox` | installed `/usr/local/bin/greenbelay` 6.39.0 fed `git push origin feat/triage-inbox`, isolated HOME | `push-preview unconfirmed no_interface_change`; diff lists `docs/mockups/triage/{HealthReports,Mobile,Palette,Review,Today}.dc.html`, `proposal.html` |

## Implementation review

- implementation-review: approve-with-changes, then delta approve-with-changes (record only, filled here); 119k, 68 s; delta 37k, 34 s.
- backend: approve-with-changes, delta approve; restore remedy now says it restores as first added. 67k, 60 s.
- lang:rust: approve-with-changes, delta approve; doc comment fixed, `ticket_key` renamed. 61k, 40 s.
- unix: approve-with-changes, delta approve. 55k, 24 s.

## Full reviews (reference)

- backend (sonnet): round 1 approve-with-changes, 3 findings, 40k, 55 s; round 2 approve-with-changes, 1 low, 32k, 24 s.
- lang:rust (sonnet): round 1 approve-with-changes, 2 findings, 46k, 46 s; round 2 approve-with-changes, 1 low, 27k, 19 s.
- tui (sonnet): round 1 approve-with-changes, 3 findings, 35k, 29 s; round 2 approve-with-changes, 1 low, 13k, 13 s.
- unix (sonnet): round 1 approve-with-changes, 2 findings, 36k, 34 s; round 2 approve-with-changes, 1 low, 20k, 18 s.
- codex: approve-with-changes. (1, high) kb-vision should raise a finding, not pass: rejected, artboards are not interface (`is_ui_path`), so `standing` is never reached, and the ticket's acceptance is a push without a preview. (2, medium) push an explicit SHA while HEAD differs: carried into implementation.
- Carried (round 2, low): the remedy tests add the `ticket:` line by script, after `git checkout` when the path is absent and before `git add`.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,tui,unix body-sha=dccf041c3787 -->
