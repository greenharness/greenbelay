+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Fingerprint root rule files whatever their case

## Question

`implementation_review::RULE_FILES` matches root rule files by exact case, so a
root `claude.md` or a `CLAUDE.local.md` is not part of the rules fingerprint,
although an agent loads it as instructions on macOS. A review pass can then
carry over a change to that file's rules.

Found while working
[Match agent guidance names case-insensitively](epic-basin-match-agent-guidance-names-case-insensitively.md),
whose plan leaves `RULE_FILES` and `RULE_DIRS` unchanged.

## Look at

- `crates/greenbelay-process/src/implementation_review.rs`: `RULE_FILES`,
  `RULE_DIRS` and `instructions`.

## Answer looks like

- The fingerprint takes a root rule file whatever its ASCII case, and
  `CLAUDE.local.md`, with test rows for `claude.md` and `CLAUDE.local.md`.

## Done when

A change to either file at the root changes the rules fingerprint, and the tests
show it.

## Resolution

gist: the rules fingerprint takes a root rule file, `.adr/` and `.claude/` in any ASCII case, and `CLAUDE.local.md` and `AGENTS.override.md` too.

`RuleFiles::covers` compares the ASCII-lowercased path. A commit changing only a
root `claude.md`, or only a root `CLAUDE.local.md`, changes both rules
fingerprints: `root_instruction_files_in_any_case_move_both_fingerprints` shows
it on a git repository. A repository tracking such a file is asked for a review
again, once; any other keeps its fingerprint. An untracked `CLAUDE.local.md` is
not seen, since the fingerprint reads the pushed tree.

Plan: `docs/plans/2026-12-24-fingerprint-rule-files-any-case.md`.
