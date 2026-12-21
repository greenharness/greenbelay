# change-cause

A change to a harness part (a hook or guard rule, a skill, an agent
definition, a gate, always-on text) made to reduce a mistake names the cause
it targets (decisions ADR-0079, `harness.change-targets-a-counted-cause`).
`greenbelay change-cause` checks that the change names it.

```
greenbelay change-cause --title <title> (--base <ref> | --path <p>... [--plan-file <f>]...)
                        [--body-file <file>|-] [--json] [--quiet]
```

## The rule

1. No changed path is a harness part: `ok (not a harness change)`. A harness
   part is a path under a `rules/`, `hooks/`, `skills/`, `agents/` or
   `assertions/` directory (at the top, under `src/`, or under
   `crates/<crate>/src/`), under `plugin/` or `.claude/`, a `SKILL.md`,
   `greengate.conf`, or `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`. `docs/`,
   `tests/` and fixtures never match.
2. An `Exempt: <reason>` line in the body or a changed plan exempts the
   change; the reason must not be empty.
3. A title whose conventional type is not `fix` or `hotfix` is exempt by
   type (a feature, a rename, a fix to the guidance itself is another
   reason). A title that is not conventional (`Fix: x`) is judged as a fix.
4. Otherwise the body or a changed `docs/plans/*.md` (not `.reviews.md`)
   carries a `Cause:` line and a `Target:` line, each with a value. A label
   starts a line (after indent, a list marker, `>` or `**`); one inside a
   fenced block does not count.

## Exit codes

| code | meaning |
|---|---|
| 0 | not refused |
| 1 | refused: a fix touches the harness and names no `Cause:`/`Target:` |
| 2 | usage (no `--title`, `--base` with `--path`, `-` with a terminal stdin) |
| 3 | an I/O or git failure (an unreadable file, a missing ref, a shallow clone); never 0 |

`--base` reads `git diff -z --name-only --no-renames <ref>...HEAD`, so a file
moved out of `rules/` still counts. In a shallow CI clone run
`git fetch --unshallow` first.

## Known gaps

- The title type is the only signal: a mistake-reducing change titled
  `chore:` escapes.
- A `fix` that touches only generated text (a block of `AGENTS.md`) or a
  plugin manifest is refused unless it says `Exempt:`.
- The harness-path list is a private copy (`DIRS` in
  `crates/greenbelay-process/src/change_cause.rs`): a new harness directory is
  added there and to the path test.
- The check asks that a cause is named, not that it is a valid one; the
  recount of ADR-0079 is a separate measure.

## Outcome on the fix PRs of 2026-11-21 to 2026-12-21

`tests/change_cause.rs` runs the rule over the 112 `fix` PRs merged in
greenbelay and greengate in that month (the blue-factory 84 were not in
reach). None names a `Cause:` or `Target:`. 81 touch no harness part, 31 do
and would be refused, none exempt by type (every title is a fix). A hand
read of the 31 finds 2 false positives (a generated `AGENTS.md` text fix and
a plugin version bump): 6%, under the one-fifth bar below.

## Wiring bar

Do not wire the check into a gate or CI while more than a fifth of its
refusals are false positives on a sampled read. Re-measure the share of
harness `fix` PRs that name both lines monthly with `--base`, and add a
count of refused, exempt and named verdicts when it is wired.
