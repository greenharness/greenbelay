---
status: done
branch: prog/follow-ups/f49-greenbelay-plan-review-role-names
repos: [greenbelay]
ticket: decisions:follow-ups/f49-greenbelay-plan-review-role-names
plan-id: p-01M9KESHK376M0F53RGMRPGBHD
---
# plan-apply and plan-review record name roles and dispositions clearly

## Review panel

👉 **Decide:** none — approve if accepting agent names as roles, with listed refusals, is the fix.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, lang:rust, unix, tui (sonnet-5-5).
**Changed by review:** resolve only on the launch path; `record` resolves all roles before writing; Verification section.
**Verdicts:** round 2: 4 approve (backend approve-with-changes, low); 5 low carried into implementation; words 324 → 524 (×1.62, fixes to unverifiable statements); remove 0, merge 0.

## Picture

```
stdin role "plan-review-unix" ──resolve_role(known launches)──> "unix"
                                   └─ no match ──> error listing known roles
```

The picture shows, for both commands, a role given as an agent name resolving to the plan's own role, or failing with the list.

## Goal

`plan-apply` takes a role such as `lang:rust`, while the agent a person sees
is `plan-review-language`; `plan-review record` rejects a free-text
disposition without saying what the finding's number field is. Both accept
the agent name where it names one role, and each refusal lists what it
accepts.

## Non-goals

No change to the ledger schema, the block roles, or `plan-review record`'s
output on valid input.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: error text only)

## Behaviour

- A new `plan_review::resolve_role(given: &str, known: &[String]) ->
  Result<String, String>`; `known` is the completed launches' roles,
  deduplicated (a resumed round repeats a role) and sorted. An exact match
  wins; else the name with `plan-review-` stripped is tried
  (`plan-review-unix` is `unix`); `language` (or `plan-review-language`)
  maps to the one `lang:<x>` in `known`. With several: "`language` is
  ambiguous; use one of `lang:rust`, `lang:go`"; with none: "this plan has
  no lang: reviewer". Otherwise
  `` `x` is not a reviewer of this plan; one of `a`, `b` `` (the given name
  printed with `{:?}`; when `known` is empty, the named roles and
  `lang:<language>`, for example `lang:rust`).
- `plan-apply` resolves a finding's `role` only on the launch-lookup path
  of `gather`; a finding with an inline `patch` is untouched and needs no
  launch. The resolved role keys the cache, the launch search and the
  no-launch error, which names the agent through `agent_for`
  (`plan-review-language (lang:rust)`), lists the completed roles and ends
  with the next step (re-run that reviewer or correct the role).
- `plan-review record`: `parse_findings` runs first, then a pass inside
  `record` after the launches are loaded resolves every stdin role before
  any ledger line is written, stores the resolved role, and refuses an
  unmappable one with that list, writing nothing.
- The disposition error keeps its `finding i:` prefix and list, and only
  for `disposition` (not severity) adds that `n` is the finding's number:
  `unknown disposition x; one of accepted|rejected|decision (the finding
  is named by its number in "n", not by text)`.
- Every new refusal is one line on stderr as `greenbelay: <why>`, no
  colour, stdout empty, and the exit code the existing path for that case
  gives (1 at runtime, 2 for usage); unit tests assert the text and the `record` CLI tests assert exit 1, empty stdout and one stderr line.

## Phases

- Phase 1 — `crates/greenbelay-process/src/plan_review.rs`,
  `plan_apply.rs`, `review_outcomes.rs`: the resolver, both call sites, the
  error text, unit tests (agent name, exact `lang:rust` beating the
  `language` alias, `language` with one, two and no langs, empty `known`,
  unknown role listing, inline patch with no launches still applies, a
  batch with one bad role writes nothing, disposition text), one PR.

## Verification

- `plan-review record` with role `plan-review-unix` writes ledger role `unix`.
- `plan-apply` with `plan-review-language` and one `lang:rust` launch
  (resumed twice) gives the same patches as `lang:rust`.
- Role `nope`: non-zero exit, one stderr line listing the completed roles.
- A valid finding's output is byte-identical to before.

## Full reviews (reference)

Round 1: backend, lang:rust, unix, tui all approve-with-changes, all accepted. Round 2: backend approve-with-changes (low), lang:rust approve, unix approve, tui approve. Carried into implementation: the `plan-apply` finding label uses the resolved role; Verification entries for the two-lang and disposition refusals; the refusal is the last stderr line (not the only one); the list reads "or the named roles when none completed"; the `{:?}` quoting differs from the backticks elsewhere.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,unix,tui body-sha=8225a9f4fcae -->
