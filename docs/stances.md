# Stances

A rule does one of four things, and the middle ones are the point:

| stance | effect |
|---|---|
| `observe` | records the firing and says nothing at all |
| `advise` | puts the reason into the model's context; refuses nothing |
| `fix` | corrects the command and runs it once, with a note saying what ran instead |
| `deny` | refuses the tool call, with the reason and the remedy |

The order is `observe < advise < fix < deny`. Where stances meet, this is the
precedence, stated once:

- `max_stance` caps first: a rule capped at `advise` held at `fix` is `advise`.
- `fix` needs a rewriter. A rule without one (everything but
  `glob-in-flag-value`, `equals-separator`, `pipe-to-tail` and
  `agent-preferred-model` so far) resolves `fix` to `deny`; so does a rewrite
  that cannot be made safely (another shell than zsh or bash, an escape in the
  word, a pipeline inside a substitution or one holding a `cd`, an `exec` or a
  bare assignment, a `head` or early-exiting `grep` sink, a result that would
  fire again, a preferred model the Agent tool does not take). Such a refusal
  is journalled `fix-failed` beside its `denied` record.
- `agent-preferred-model` rewrites in its own hook path: at `fix` it sets the
  launch's `model` to the definition's `preferred-model` (one of `sonnet`,
  `opus`, `haiku`, `fable`) and keeps every other field. A call that names a
  model, or whose prompt opens `model-fallback:`, is left alone, so the
  fallback launch the note describes is never rewritten back.
- An explicit `deny`, and `denyAgents`, stay refusals: they are never
  rewritten.
- `review-without-features` ships at `deny` and has no rewriter, so `fix` is
  `deny`. At `advise` its text joins the launch's other advice or
  `agent-preferred-model`'s fix note; at `observe` it only journals. A launch
  it refuses drops that rule's correction, journalled `fix-dropped`.
- The corrected command is sent as `updatedInput`, which Claude Code honours
  only beside a `permissionDecision`. In `bypassPermissions` mode that is
  `allow` (prompts are already off); in every other mode it is `ask`, so a
  rewrite never silences a prompt. Nothing else greenbelay does emits `allow`.
- A rule that has a rewriter and fires at another stance journals
  `would-fix` for the call, which is the evidence for moving it to `fix`.
  Every rule keeps its current default stance. `greenbelay status` shows each
  rule's `fixed`, `fix-dropped`, `fix-failed` and `would-fix` counts beside
  the others; `would-fix` and `fix-failed` sit beside the call's own record,
  so they are never counted as a firing of their own.
- A refusal from another rule on the same command wins: the correction is not
  applied and is journalled `fix-dropped`.
- `fixed` is journalled when the correction is made, before the person
  answers an `ask`. A prompt the person then declines still counts as
  `fixed`, so a count of `fixed` is an upper bound on commands that ran.
- `=ls -l` (zsh's path-of-command form) and `=(…)` are never rewritten:
  they are deliberate, and quoting them would break a working command.

`observe` and `advise` are not two ways of saying "not blocking yet".
`additionalContext` enters the model's context and therefore changes its
behaviour, which contaminates the rate the observation exists to measure. **A
rule that talks is intervening.** That is why the two are named differently
and why `backtest` numbers from an `advise` rule are not comparable with the
numbers that justified promoting it.

That contamination is also what makes it measurable. `greenbelay backtest
--compliance` reads the two stances against each other: what a model did
after an `advise` fired, beside what it did after an `observe` fired and
said nothing. The second is the rate the habit corrects on its own, and an
`advise` that does not beat it is costing context tokens for nothing. See
[measuring and graduating](measuring.md).

## Changing one

Takes effect on the next command; nothing to restart.

```sh
git config --global greenbelay.pipe-to-tail.stance observe
git config --global greenbelay.stance observe          # every rule
```

The ladder, most specific first:

```
rule.default_stance  <  greenbelay.stance  <  greenbelay.<id>.stance
```

then capped at the rule's own ceiling, and clamped to `observe` if the guard
is switched off.

## Ceilings

Every rule declares the loudest stance it may ever take. For most rules that
is `deny`, and the ceiling changes nothing. A rule whose finding is an
estimate — "this loop may make hundreds of requests" — is capped at
`advise`: refusing a command on an estimate would claim a certainty the
analysis does not have.

The cap is applied after every configured key, so neither
`greenbelay.stance deny` nor the rule's own key can pass it, and
`graduate --to deny` refuses a capped rule with the reason. `greenbelay
rules` prints each rule's ceiling beside its stance.

`push-browser-check` ships at `advise` with a ceiling of `deny`; where the
`browser-check` agent is not installed, under `deny` it says so as advice
and holds nothing ([the push browser check](push-browser-check.md)).

`features-unsynced` ships at `observe` with a ceiling of `advise`: it counts
and never holds a push ([the features sync count](features-unsynced.md)).

## Raising a stance for named agents

`greenbelay.<id>.denyAgents` lifts one rule from `advise` to `deny` for the
subagent types it lists, and leaves every other agent, the main conversation
included, at the configured stance. It never raises `observe` (a switched-off
guard, a shadow session, a rule set to observe), and the rule's ceiling still
applies. `symbol-grep-not-lsp` is the only rule that reads it.

The refusal is told once per pattern and agent (`grep <pattern> @<agent id>`),
so a parent session that was already advised on a pattern does not stop its
worker's refusal. Every other stance keeps the session's `grep <pattern>` key
unchanged. A refusal whose record cannot be written falls back to `advise` and
is journalled `unrecorded`, because refusing every retry would break the
promise in the refusal text: the same search again runs.

## Why git config and not a committed file

Promotion power stays on the machine, with the person. A rule that a committed
file could promote to `deny` would mean cloning a repository hands it the
power to refuse your shell commands.

This is enforced three times, because neither of the first two was enough.

1. `greengate.conf`'s parser will not name these rules, so a committed manifest
   cannot reach them.
2. amont's config reader lets a repository's committed policy `set` lines
   outrank system and global git config — right for a hook manager, wrong for
   a guard — so this project reads git config itself, without that ladder.
3. Git's own search order ends at `--local` and `--worktree`, and the last
   file wins. A `.git/config` therefore outranked your `--global` answer
   without any of amont's machinery being involved — and the agent whose
   command was just refused can write one, since `git config` is not a
   command any rule here objects to. So the reader takes **`--global`, then
   `--system`, and nothing else.**

A stance answers to your own git config and to nothing a repository carries or
a process standing in one can write. A file your global config `include`s or
`includeIf`s counts as your own: git skips those for a scoped read unless asked,
and this reader asks. `graduate` and `demote` write `--global`
for the same reason.

One consequence worth stating plainly: `git config greenbelay.<rule>.stance`
run inside a repository writes `--local` by default, and this tool will not
read it. Pass `--global`, which is what every example here does.
