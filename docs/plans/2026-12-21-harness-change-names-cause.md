---
status: done
branch: prog/follow-ups/t86-harness-change-names-cause
repos: [greenbelay]
adrs: [ADR-0079]
ticket: greenbelay:follow-ups/t86-harness-change-names-cause
plan-id: p-01MACE94XKQPK5NAFVKFRPZ2GY
---
# A harness change names its cause and target

## Review panel
👉 **Decide:** none — approve if a command-line check of title, body, plans and paths is enough before any wiring.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, unix, tui, po, architect (sonnet-5-5).
**Changed by review:** fail-closed exit codes (3 for git/IO), hand-labelled fixture rows with pinned counts, anchored component path matcher.
**Verdicts:** 6 approve-with-changes in each round; 6 carried (see the reviews file); words 426 → 867 (×2.03, additions fix unverifiable statements); remove 0, merge 0.
📄 Full reviews: [2026-12-21-harness-change-names-cause.reviews.md](2026-12-21-harness-change-names-cause.reviews.md)

## Picture
```
title, body, plans, paths
   -> judge ->
NotHarness | Exempt | Named | Refused
```

The check turns four inputs into one verdict; only Refused exits 1.

## Goal
ADR-0079 (`harness.change-targets-a-counted-cause`) asks a mistake-reducing
change to a harness part to name a `Cause:` and a `Target:` in its PR body or
plan, or an exemption. Adherence was 0 of 84 `fix` PRs (blue-factory t23), so
the ask becomes a check: `greenbelay change-cause` reads a PR's title, body
and the plans it lands, and exits 1 when a mistake-reducing harness change
names neither both lines nor an exemption.

## Non-goals
- No wiring into CI or a push gate: the check is the command and its rule. A
  follow-up ticket files the wiring, with the bar below.
- No judgement of whether the named cause is valid (count, window, owner's
  spelling): ADR-0079's recount is a separate measure.
- Known gaps, written into `docs/change-cause.md`: the title type is the only
  signal, so a mistake-reducing change titled `chore:` escapes; a `fix` that
  touches only generated blocks (`AGENTS.md`) is refused unless it says
  `Exempt:`.

## Phases
1. The rule, the command and its tests: `crates/greenbelay-process/src/change_cause.rs`, `crates/greenbelay-process/src/lib.rs`, `src/main.rs`, `tests/change_cause.rs`, `tests/fixtures/change-cause/fix-prs.json`, `docs/change-cause.md`, `docs/SUMMARY.md`.

## Steps
1. `change_cause.rs`: a pure, IO-free `judge(title, body, plans, paths)`
   returning `NotHarness`, `Named`, `Exempt(reason)` or `Refused(missing)`.
   - Harness part = a changed path, matched on `Path::components` with each
     pattern anchored at the repository root: a `rules/`, `hooks/`,
     `skills/`, `agents/` or `assertions/` directory under `crates/` or
     `src/`, or at the top level; `plugin/`; `.claude/`; a `SKILL.md`;
     `greengate.conf`; and the always-on files `AGENTS.md`, `CLAUDE.md`,
     `GEMINI.md`. Tests, fixtures and `docs/` never match (`docs/rules/x.md`
     and `tests/fixtures/a/rules/b` are negative cases). The list is local:
     the two existing matchers (`implementation_review`,
     `agent_guidance_written`) answer other questions and a shared one is a
     refactor outside this ticket.
   - Mistake-reducing = conventional type `fix` or `hotfix` (optional scope
     or `!`). feat, refactor, docs, chore, test, build, ci, style, perf and
     revert are exempt by type (another reason: a feature, a rename, a fix to
     the guidance itself). A title that is not conventional is refused when
     it touches a harness path (fail closed). An `Exempt: <reason>` line with
     a non-empty reason, in the body or a plan, exempts any title.
   - `Cause:` and `Target:` lines: at the start of a line (after indent, a
     list marker, a quote mark or `**`), a non-empty value, outside a fenced
     code block, in the body or in any changed `docs/plans/*.md` (not
     `.reviews.md`).
2. `src/main.rs`: the `Sub` variant, the `(name, Sub)` table entry and the usage line.
   `greenbelay change-cause --title T [--body-file F|-] [--path P]...
   [--plan-file F]... [--json] [--quiet]`, or `--base REF` in place of
   `--path`/`--plan-file` (the two are rejected together): the paths and the
   changed plans come from `git diff -z --name-only REF...HEAD`, run in the
   CLI layer only.
   - Exit 0 not refused, 1 refused, 2 usage (no `--title`; `-` with a TTY
     stdin; `--base` with `--path`), 3 I/O or git failure (an unreadable file,
     a missing ref, a shallow clone): fail closed, never 0.
   - stdout: one line, `change-cause: ok (named)`, `ok (not a harness
     change)` or `ok (exempt: <reason>)`; `--quiet` prints nothing; `--json`
     prints `verdict`, `missing`, `exempt_reason`, `paths`. A broken pipe ends
     quietly.
   - stderr on refusal, 80 columns, no colour: `change-cause: refused: a
     fix touches the harness` then `and misses <the labels>`, the matched paths
     (at most 5, `+N more`), a paste-ready block (`Cause: <the cause, as its owner spells it: a rule name>`, `Target: <its count, and what it should fall to>`, or `Exempt: <reason>`) and the rerun
     command. A usage error prints the corrected example.
3. Tests: unit tests, one per clause, so removing the type, path, Cause,
   Target or Exempt check fails one; negatives for an empty value, a label
   mid-line and a label inside a fence. A fixtures test over the 112 `fix`
   PRs merged 2026-11-21 to 2026-12-21 in greenbelay and greengate
   (`tests/fixtures/change-cause/fix-prs.json`: title, changed paths and the
   `Cause:`/`Target:`/`Exempt:` lines found in body and plans; captured with
   `gh pr list --search merged:…` on 2026-12-21). The blue-factory 84 are not
   reachable, so this set replaces them. Each row carries an `expected`
   verdict, and the test also pins the counts: refused, exempt by path (not a
   harness change) and exempt by type, summing to 112. Labelled positive and
   negative cases cover a harness fix with and without the lines. A binary
   test covers the exit codes, `--body-file -`, and a git failure on a
   temporary repository.
4. `docs/change-cause.md` (the rule, the exit table, the known gaps, and the
   wiring bar: do not wire it into a gate while more than a fifth of a
   sampled read of its refusals are false positives) and a CHANGELOG fragment.

## Code review
- greenbelay: backend, lang:rust, unix, tui

## Verification
`cargo test change_cause` and `cargo test --test change_cause`. Checks (input,
expected, actual):
- the 112-PR fixture: refused R, exempt by path P, exempt by type T, counts
  recorded in the Outcome below once measured and then pinned;
- a harness `fix` with no Cause/Target: exit 1, stderr names both lines;
- the same with both lines: exit 0; with `Exempt: reason`: exit 0;
- `--base nosuchref`: exit 3; `--body-file -` on a TTY: exit 2.

## Outcome
Observed before the push: the 112 fix PRs of 2026-11-21 to 2026-12-21 (greenbelay 53, greengate 59) give 31 refused, 81 not a harness change, 0 exempt by type; none names `Cause:`/`Target:`. A hand read of the 31 finds 2 false positives (a generated `AGENTS.md` text fix, a plugin version bump), 6%, under the one-fifth bar. `--body-file -` on a terminal is a usage error (a unit test passes `Stdin::Terminal`; no pty in CI). Implementation review round 1 fixed: out_line errors (BrokenPipe only is quiet), exhaustive match, names, only listed types exempt, root-relative plan reads (a plan the change deleted is skipped), `--name=value` and `-h` as a value, `--base` starting with `-`, refusal text naming the missing label, tests that call `judge`.

## Implementation review
- implementation-review (opus): round 1 approve-with-changes, 7 findings fixed; Delta and confirming Delta approve-with-changes, 4 cosmetic or test findings fixed.
- backend, lang:rust, tui: round 1 approve-with-changes, fixed or deliberate (unbounded body read, typed error enum, `--` marker); Delta approve.
- unix: round 1 approve-with-changes, fixed; Delta approve-with-changes (help via out_line, stderr failure) fixed; confirming Delta approve.

## Your steps
none

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,unix,tui,po,architect body-sha=ab367f5247ae -->
