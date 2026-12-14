+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# A fix-stance rewrite where no prompt can be answered

## Question

A rule at stance `fix` sends its rewrite as `ask` with `updatedInput` in every mode but `bypassPermissions` (`RewritePermission::for_mode`, `crates/greenbelay-guard/src/decision.rs`). In `dontAsk`, and in a headless `claude -p` run, nobody can answer that prompt. The call is then refused without the reason today's refusal gives. What should a rewrite send in those modes? Two candidates: a refusal carrying the rule's reason, or `allow` where prompts are off anyway. Is a headless `-p` run told apart by its `permission_mode`, or by something else? This gates any default moving to `fix` (plan `docs/plans/2026-12-13-hooks-fix-the-command.md`, "Implementation review (PR b)"; unix and backend reviewers of #495).

## Look at

- `RewritePermission::for_mode` and the `Decision::Rewrite` emitter in `crates/greenbelay-guard/src/decision.rs`
- `on_bash` and `on_agent` in `src/hook.rs`, the two `Decision::Rewrite` sites
- `tests/hook.rs`: `a_fix_asks_in_every_mode_but_bypass` and `a_fixed_agent_launch_asks_in_every_mode_but_bypass`
- What Claude Code does with `ask` + `updatedInput` in `dontAsk` and under `-p`, seen in a live session

## Answer looks like

A merged pull request in which a rewrite in `dontAsk` (and in a headless run, where it can be told apart) never sends `ask`, with a `tests/hook.rs` case per mode. It also records what a live default-mode session showed for an Agent launch under `ask` + `updatedInput`. Or a Resolution saying why `ask` is right there.

## Resolution

gist: a `fix` rewrite in `dontAsk` is a `deny` carrying the fix note; a headless `-p` run is not told apart and keeps `ask`.

- `RewritePermission::for_mode("dontAsk")` is `Refuse`, emitted as `deny` with the note and "send it again as corrected" (Bash and Agent both). `allow` was rejected: it would run a call the person's rules never allowed.
- The hook payload carries only `permission_mode`, the mode a `-p` run's flags set; nothing separates a headless run from an interactive one, so no refusal is keyed on it.
- Not observed live: no interactive session was available to a ticket agent, so what Claude Code shows for an Agent launch under `ask` + `updatedInput` in a default-mode session is not recorded here.
- Tests: `a_fix_refuses_with_its_reason_in_dont_ask`, `a_fixed_agent_launch_refuses_in_dont_ask`, and `only_bypass_mode_allows_a_rewrite` extended.
