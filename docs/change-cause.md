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

## Fresh sample before wiring (2026-12-22)

Every `fix` PR of greenbelay and greengate outside the month above that the
check refuses, body and landed plans read: 17 greenbelay, 35 greengate. The
whole population, read once.

A refusal is true when the PR as a whole corrects what a harness part does,
wherever the corrected line sits.

- greenbelay (#10, #12, #36, #37, #50, #82, #93, #129, #137, #140, #148, #158,
  #160, #176, #182, #271, #283): false, #271 (an installer and doctor fix).
- greengate (#28, #35, #85, #116, #121, #126, #128, #152, #165, #169, #171,
  #176, #187, #192, #216, #219, #231, #254, #256, #258, #267, #274, #276,
  #300, #306, #335, #338, #395, #409, #418, #420, #421, #448, #497, #804):
  false, none.

1 of 52 (2%), under the one-fifth bar. Counting only an edit inside the
harness path itself (greenbelay #271, #283, #93, #50, #12; greengate #171,
#335) gives 7 of 52 (13%): those change a guard or gate from a helper file, so
the path list misses some helpers. 16 old greengate refusals carry a
non-conventional title and are not `fix` PRs; all false would give 25%, and
conventional titles are now required by the commit gate.

## Where it runs

`.github/workflows/change-cause.yaml` judges every pull request of greenbelay,
and again when its description is edited. It builds nothing (ADR-0111): it
runs a released binary pinned by version and SHA256. A rule or path-list
change therefore reaches CI only after a release and a bump of both values in
`change-cause.yaml` and `change-cause-recount.yaml`. A PR that edits the
workflow can escape the check; only review catches that. On a refusal, edit
the description: "Re-run jobs" replays the old one.

## Monthly recount

`.github/workflows/change-cause-recount.yaml` runs on the 1st for the previous
month, or by hand:

```
gh workflow run change-cause-recount.yaml -f month=2026-11
```

The job summary counts the five verdicts, gives the named share
`named / (named + refused)` and lists the refused PRs. Each PR is judged with
`--base <merge commit>^1` at its head. The counts are retrospective, so a
refused PR is a candidate escape, not proof that it merged red.

## Wiring bar

Keep the check out of a gate while more than a fifth of its refusals are false
positives on a sampled read. It was wired on the sample above.
