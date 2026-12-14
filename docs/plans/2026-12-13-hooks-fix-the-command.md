---
status: done
plan-id: p-01M9QY94EAVW3Z13HEWMHGN3E2
branch: feat/fix-pipe-to-tail
repos: [greenbelay]
adrs: []
---
# Hooks fix the command instead of refusing it (greenbelay)

## Review panel
👉 **Decide:** none; approve if shipping rewrites at today's stance (`would-fix` journal first), then flipping to `fix`, is the right pace.
📍 greenbelay · 3 PRs · next: spike `ask`+`updatedInput`, then PR (a). Panel: backend, rust, unix, tui, architect, po (all sonnet).
**Changed by review:** `allow` only in bypass mode, `ask` otherwise; pipefail scoped to the span; ship at `would-fix` first.
📄 Full reviews: [2026-12-13-hooks-fix-the-command.reviews.md](2026-12-13-hooks-fix-the-command.reviews.md)
**Verdicts:** 6 approve-with-changes, backend delta approve; 6 carried; words 623 → 731 (×1.17); remove 0, merge 0.

## Picture

```
 today                         after this plan
 -----                         ---------------
 Bash/Agent call               Bash/Agent call
      |                             |
   [rule fires]                  [rule fires, stance fix]
      |                             |
   DENY + reason                 rewrite command / model
      |                             |
   agent retries (1-5 calls)     updatedInput -> runs once
```

A call with a known correction used to be refused and retried by the agent; after this plan the hook applies the correction and the call runs once.

## Context
`/tmp/detaudit/ranked.md` item 3: four refusals each have one known correction (14 days: pipe-to-tail 638, glob-in-flag-value 582, agent call missing model 332, equals-separator 163; ~1,700 wasted calls).
Decisions taken by the person: a new `fix` stance; rewrites use `updatedInput`, which needs `permissionDecision`; pipe-to-tail is corrected by `pipefail`.
Review refinement: `allow` only when `permission_mode` is `bypassPermissions` (prompts are already off); in every other mode emit `ask` with `updatedInput`, so a rewrite never silences a prompt. Spike first: confirm in the installed Claude Code that `ask`+`updatedInput` shows the corrected command.

## Approach
1. `decision.rs`: `Decision::Rewrite { input, note }` emitting `hookSpecificOutput{PreToolUse, permissionDecision, updatedInput, additionalContext}`. `allow` appears only from Rewrite in bypass mode; update the module note and README.md:70. The emitter copies the original `tool_input`, swaps only `command` (or `model`), keeps `timeout`, `run_in_background`, `description`. Note, one line, each command cut to a 160-character excerpt and the opt-out always last: `greenbelay fixed (<rule>): corrected <before> to <after>; to refuse instead, in this repository: git config greenbelay.<rule>.stance deny` (worded for both `allow` and `ask`).
2. Rewriters, pure `Option<String>`, next to each rule, run only under the zsh/bash dialect (`tool_shell::dialect()`; any other shell gets no rewrite and no refusal); edits applied by span right to left; re-lex and require the rule no longer fires and the argv differs only in quoting, else fall back to refusal:
   - glob-in-flag-value: `--include=*.ts` -> `--include='*.ts'` (escape `'`).
   - equals-separator: quote the bare word; `==` -> `=` only in a POSIX `[`/`test` simple command, never `[[ ]]`.
   - pipe-to-tail: wrap only the finding span as `( set -o pipefail; <span> )`, so other pipelines and shell state are untouched; skip if already set or the span has `exec`/`cd`/assignments; keep the `git tag` exemption. The note says the exit status now reflects the left side.
3. New stance `fix` (observe < advise < fix < deny) in `stance.rs`/`rules/mod.rs`; `Rule.rewrite: Option<fn>` for Bash rules; the Agent rule rewrites in `on_agent` outside that contract. Update every `Stance` consumer (compliance, graduate, harness_review, doctor, rule_table, backtest, shadow, journal); `max_stance: Advise` caps `fix`; `fix` on a Bash rule with no rewriter resolves to `deny` (the Agent rule is exempt: `on_agent` is its rewriter); a failed rewrite falls back to `deny`, never `allow`. An explicit `stance deny` and `denyAgents` stay refusals. Precedence stated once in `docs/stances.md`.
4. `on_bash` and `on_agent` (`src/hook.rs`): at stance `fix` emit Rewrite (Deny/Advise keep refusing); journal `fixed`, or `would-fix` when the rule is not yet at `fix`. Agent: rewrite only when the definition names a preferred model; `AgentLaunch` gains the raw `tool_input`; the note names the model chosen.
5. Release order, one PR each: (a) Rewrite, stance, glob, equals; (b) agent model; (c) pipe-to-tail. Each ships at its current stance journalling `would-fix`; after a few days of data a follow-up flips the defaults to `fix`.
6. Docs: `docs/rules.md`, `docs/stances.md`, CHANGELOG (default changes from refuse to rewrite), `greengate agents-md`. `status` prints per-rule `fixed` counts as plain text.

## Critical files
`crates/greenbelay-guard/src/{decision,stance,compliance,graduate,harness_review,doctor,payload}.rs`, `crates/greenbelay-guard/src/rules/{mod,pipe_to_tail,glob_in_flag_value,equals_separator,agent_preferred_model}.rs`, `src/hook.rs`, `src/rule_table.rs`, `tests/hook.rs`.

## Non-goals
Verbs from ranked.md items 1, 2, 4-14. Rewriting rules whose correction needs judgement.

## Code review
- greenbelay: backend, lang:rust, unix, tui, architect

## Verification
- Unit tests per rewriter: exact output, idempotent, re-lex quiet, quotes/`$`/newlines/heredocs, exemptions; `false | tail` rewrite exits non-zero; `a | head; b | grep` keeps its status.
- `tests/hook.rs`: payload in, JSON out keeps every original field; `allow` only with `updatedInput` in bypass mode, `ask` otherwise; settings `ask` still prompts; only greenbelay emits `updatedInput` in the hook chain.
- Backtest on a sanitized fixture committed from `/tmp/detaudit/calls.jsonl`: every firing rewrites to a command that no longer fires; hand-check 30 samples for preserved meaning.
- Live: `echo ===`, `grep -r x --include=*.ts`, `git push | tail`, an Agent call without model; the transcript shows the rewritten command and the note; `status` shows `fixed`.
- Success after 14 days: refusals of the four rules plus same-session retries after `fixed` under 10% of the 1,700 baseline. Rollback: over 5% of `fixed` calls followed by a failure or retry within 2 calls demotes that rule to `advise`; `stance advise` restores today's behaviour byte for byte.
- Local checks, then PR via worktree-task, merge-when-green.

<!-- panel: repos=greenbelay reviewers=backend,architect,language:rust,unix,tui,po body-sha=fc63d2f03293 -->

## Implementation review (PR a)
- tui, lang:rust, unix, backend, architect (sonnet) and implementation-review (opus): all approve-with-changes.
- Fixed: note wording ("corrected", bounded excerpt, opt-out always kept); `with_field` returns `None` for a non-object input and the call is refused; exhaustive `Stance` arms; `=ls`/`=(…)` left to the refusal; unit tests per rewriter; journal tests for `fixed`, `fix-dropped`, two rules, a failed fix; PowerShell no-op test; CHANGELOG note; renames.
- deliberate: `Rule.rewrite` as an enum and a `Stance::refuses()` helper (architect) wait for PR (b), when a second in-hook rewriter exists. `status` per-rule `fixed` counts and the sanitized backtest fixture move to PR (c), when all three rewriters can be replayed together.
- Observed (piloted hook, zsh): `echo ===` and `grep -r x --include=*.ts .` at stance `fix` give `ask` in default mode and `allow` in `bypassPermissions`, each with `updatedInput` keeping `timeout` and `description`. Whether Claude Code shows the corrected command under `ask` is documented, not yet seen live: the PR ships at `would-fix`, so no behaviour changes until the default flips.
- Delta: unix, tui approve; rust, backend, architect approve-with-changes (low, kept: `Rule.rewrite` enum and `Stance::refuses()` owed to PR (b); `excerpt_of` and the non-object refusal text could move, deliberate); implementation-review blockers (same-line comment, `w`/`value` names) fixed.

## Implementation review (PR b)
- Round 1, all approve-with-changes: implementation-review (opus, 81k, 72 s; blocker `d` renamed), backend, lang:rust, unix, tui, architect (sonnet, 49-84k, 31-50 s).
- Fixed: the fix-note opt-out wrote `--local`, which the stance reader never reads; both notes now take `--global` from `decision::fix_opt_out`. Also: agent note order; an unaccepted preference says so and is journalled `deny`; private `ACCEPTED_MODELS`; `Task` covered; `tool_input` documented as pass-through.
- Delta: implementation-review, backend, rust, tui approve; unix, architect approve-with-changes, all low. Deliberate: `Rewrite::None` as a full path; the unreachable `Fix` in the inner match keeps it exhaustive; "in every repository" is left to `--global`.
- Observed (piloted hook, Agent payload, `preferred-model: opus`): at `fix`, default mode gives `ask` and bypass gives `allow`, each with `updatedInput` keeping every field plus `model: "opus"`; at `advise` it advises and journals `would-fix`. Ships at `advise`.
- Gate before any default moves to `fix` (unix, backend): `RewritePermission::for_mode` must not send `ask` in `dontAsk` or headless `-p`, and the Agent `ask`+`updatedInput` prompt must be seen live; filed to the inbox. Next: PR (c), pipe-to-tail.

## Implementation review (PR c)
- Round 1, all approve-with-changes: implementation-review (opus, 81k, 81 s; blockers: script summary to stderr, weak names), backend, lang:rust, unix, tui, architect (sonnet, 63-77k, 22-50 s).
- Fixed: a `head` or `grep -q/-m/-l/-L` reader keeps the refusal (SIGPIPE would report 141 for a good push); note says "last non-zero", not "first failure"; the clause rides `Rewrite::Command { run, effect }`; `fix-failed` journalled; outcome constants; `changes_shell` in `rules::rewrite`; exact-128, `&&`, `&` and shell-ran tests; `no-verify` stands in as the rule without a rewriter.
- Delta: backend, tui, unix, architect approve; rust found the `effect` lacking its `, ` (fixed, exact-join test, `every_effect_reads_as_a_clause`), backend a mid-pipe `head` (fixed); re-run on the new tree: rust approve, implementation-review approve-with-changes (43k, 59 s; plan record, this section).
- Rebased Delta (LAN addresses masked to `192.0.2.1` in generator and fixture, folded into the fixture commit; unix-only shell test): all six approve (implementation-review 46k, 62 s; profiles 20-23k, 11-18 s); low note kept: the mask also hits four-part version strings.
- Deliberate: `status` cell width (plain text); `findings()` formats reasons only on a firing; `sed q`/`awk exit` readers not recognised (doc says so); a non-zsh/bash dialect at `fix` journals `fix-failed` beside its refusal; stages before the writer are outside the span, so never checked.
- Observed (piloted hook, scratch git config and config dir): `git push origin main 2>&1 | tail -3; ls | head -1` at `fix` → `( set -o pipefail; … | tail -3 ); ls | head -1`, `ask` in default and `allow` in bypass, every field kept, note "…, so the exit status is now the pipeline's last non-zero one…; to refuse instead: git config --global greenbelay.pipe-to-tail.stance deny"; `… | head -3` at `fix` → `deny` plus `fix-failed`; at `deny` both refuse and journal `would-fix`; `status` reads `2 fixed, 6 denied, 2 fix-failed, 2 would-fix`.
- Observed (backtest, 374 sanitized firings from `/tmp/detaudit/calls.jsonl`, 243 dropped because their sanitized form fired differently; dotted quads masked to `192.0.2.1`): pipe-to-tail 125/150 rewritten (25 `head`/early-`grep` refusals), glob-in-flag-value 150/150, equals-separator 74/74; every rewrite stops the rule firing and is stable. Hand check on the final tree, untruncated (`--ignored --nocapture`): 36 pairs, 12 per rule (35 rewritten, 1 refused at a `head` sink), five of them multi-line `git commit -m` bodies whose `)` lands after the sink on the closing line; no pair changed meaning. Real shells: wrapped `git push 2>&1 | tail -1` exits 128 in zsh and bash where the original exits 0 (unix-only test). Full workspace `cargo test` green on `95ebec51`; on `c2f08902` one failure was my own note assertion, corrected test-only and rerun green with the targeted test and `fix_backtest`; rebased onto `0ff95dd8`, full workspace `cargo test` green (62 binaries) on the pushed HEAD; the real-shell test is `#[cfg(unix)]` because `bash` on the Windows runner can be WSL's launcher.
- Decision: `status: done` with the Live row unmet: no transcript has shown an `ask`/`allow` rewrite yet (piloted hook JSON only), and nothing ships at `fix`; the Live row and the 14-day measure move to the flip follow-up. All three PRs shipped at their current stances. Still open, filed to the inbox from PR (b): the `dontAsk`/headless gate and a live `ask`+`updatedInput` prompt before any default moves to `fix`; then the 14-day success measure and the flip.
