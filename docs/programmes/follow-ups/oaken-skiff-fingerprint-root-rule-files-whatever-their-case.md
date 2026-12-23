+++
type = "task"
mode = "afk"
status = "open"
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

## Handoff
