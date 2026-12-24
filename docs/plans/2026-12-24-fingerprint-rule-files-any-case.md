---
status: done
branch: prog/follow-ups/oaken-skiff-fingerprint-root-rule-files-whatever-their-case
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/oaken-skiff-fingerprint-root-rule-files-whatever-their-case
plan-id: p-01MAK84FJEN1644X2MX21HKK81
---
# Fingerprint root rule files whatever their case

## Review panel

👉 **Decide:** none — approve if one more review in repositories tracking such a file is the safe side.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet); ⚠ codex: usage limit.
**Changed by review:** one commit per file in the git test; untracked files stated as a limit; what the release note says.
**Verdicts:** 1 approve, 3 approve-with-changes, then 2 approve on the delta; 0 carried; words 347 → 427 (×1.23); remove 0, merge 0.

## Picture

```
rebase brings a changed root claude.md, or CLAUDE.local.md
                      today                      after
rules fingerprint     unchanged                  changed
earlier review        carried over, rules unread asked again
```

The fingerprint starts to see files an agent already loads.

## Goal

A review pass never carries over a change to a tracked root file an agent
loads as instructions, whatever the ASCII case of its name (ADR-0118): macOS opens
`claude.md` where `CLAUDE.md` is asked for.

## Non-goals

- Nested instruction files stay out of the fingerprint, as today.
- `instructions` (the records key) and the guard rules are unchanged.
- `change-cause`'s own list of always-on files is unchanged.
- ASCII case only: no Unicode case folding.
- The fingerprint reads the pushed tree's entries: an untracked file (a
  gitignored `CLAUDE.local.md`) and the content behind a symlink are not seen,
  as today.

## Code review

- greenbelay: backend, lang:rust (unix, tui left out: no command, output or exit code changes)

## Behaviour

`RuleFiles::covers(path)` in `implementation_review.rs` lowercases the path
(ASCII) once, then compares it with lowercase constants:

- `RULE_FILES`, the whole path: `agents.md`, `agents.override.md`,
  `claude.md`, `claude.local.md`, `gemini.md`, `.adr.yaml`;
- `RULE_DIRS`, a prefix: `.adr/`, `.claude/`;
- `RULE_PACKS`, a prefix: `.adr/packs/`, still left out of `OutsidePacks`.

`CLAUDE.local.md` and `AGENTS.override.md` are new names, both already
instructions for the records key. The hashed bytes stay the tree entry as git
prints it, so a repository with none of the new names or cases keeps its
fingerprint, and its passes. One that has such a file is asked for a review
again, once.

## Phases

- [x] Phase 1 — the match, its tests, the list in the doc (both places), in the module header and in the `rules_other_fingerprint` comment, and the release note (the new names, the any-case match, and who is asked for a review again, once): `crates/greenbelay-process/src/implementation_review.rs`, `docs/implementation-review.md`, `CHANGELOG.md`

## Verification

- `cargo test -p greenbelay-process --lib -- root_instruction_files`: the
  existing table gains `claude.md`, `CLAUDE.local.md`, `Agents.md`,
  `AGENTS.override.md`, `.ADR.yaml` and `.Claude/rules.md` (covered), and
  `docs/claude.md`, `claude-notes.md` and `.claudette/x.md` (not covered);
  `.ADR/packs/x.pack` is covered by `All` and not by `OutsidePacks`.
- A new test on a real git repository, named `root_instruction_files_*` so the
  same filter runs it: a commit changing only a root `claude.md`, and another
  changing only a root `CLAUDE.local.md`, each change both `rules_fingerprint`
  and `rules_other_fingerprint` from the parent's; a commit changing only
  `README.md` changes neither. The repository sets
  `core.excludesFile=/dev/null`, so a developer's own ignore file cannot drop
  `CLAUDE.local.md`.
- Both tests fail on the old match.
- `cargo test -p greenbelay-process`: the other tests still pass.

## Observed

| input | expected | actual |
| --- | --- | --- |
| `-- root_instruction_files`, old match put back | 2 fail | exit 101, 2 failed, both on `claude.md` |
| the same, new match | 2 pass | exit 0, 2 passed |
| whole suite, `amont run --stamp pre-commit-cargo-test` in the relais run | pass | first pass cut at its 20 min limit under load, no test failed; the retry passed, stamped |
| rules sha of this repository, 6.38.0 binary and this build | equal | `4fce976edd9b` from both |

## Decision log

- decided-by: agent (ADR-0080): `.adr/` and `.claude/` match in any case too, and `AGENTS.override.md` counts; the ticket names neither.
- relais run-6635a90832ef4-17680 (sonnet), accepted on attempt 1; a missing blank line in the changelog fixed by hand.

## Implementation review

- implementation-review (opus): approve-with-changes; one finding, this plan not closed, fixed here (84k tokens, 25 s). Candidate ruled fine.
- backend (sonnet): approve, no finding (72k tokens, 47 s).
- lang:rust (sonnet): approve, no finding (51k tokens, 17 s).

## Full reviews (reference)

- backend: approve-with-changes (35k tokens, 54 s), two low findings: two source comments also list the files; "tracked" in the Goal, with the untracked and symlink limits. Delta: approve (16k, 13 s).
- lang:rust: approve-with-changes (48k, 374 s): one commit per file in the test (medium); `core.excludesFile` (low); the doc comment (low). Delta: approve (17k, 13 s).
- tui: approve-with-changes (20k, 30 s): the release note says who is asked again (low).
- unix: approve (27k, 35 s): the new test's name must match the filter (low).
- codex: exit 1 twice, usage limit until 2026-12-26.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=0882e569d8e5 -->
