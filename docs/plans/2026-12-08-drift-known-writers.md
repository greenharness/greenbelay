---
status: done
branch: prog/follow-ups/t10-drift-known-writers
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t10-drift-known-writers
plan-id: p-01M9BRTPTXAEP53YZP1R2TGS8T
---
# Name the known writers in home-fingerprint-drift

## Review panel

👉 **Decide:** none — a ticket of an approved programme.
📍 greenbelay · 1 PR · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5), codex.
**Changed by review:** no remedy for known-writer changes; JSON keys sorted; git-unreadable lines stay unexplained.
**Verdicts:** 5 approve-with-changes; carried findings below; words 702 → 970 (×1.38, defect fixes); remove 0, merge 0.
📄 Full reviews: [2026-12-08-drift-known-writers.reviews.md](2026-12-08-drift-known-writers.reviews.md)

## Context

relais f08 counted 23 `home-fingerprint-drift` warnings in six days: 11 a
repository's `.git/config`, 8 `~/.claude/plugins/*.json`, 6
`~/.claude/settings.json`. The assertion names no cause, so the 4 settings
changes nothing explains are buried among about 19 that a known tool wrote.
relais f33 solved the same for its run-end warning: a second, narrower hash
per file, and one count line per known writer.

## Picture

```
 PreToolUse keeps, per watched file      PostToolUse compares
   full   = sha(all bytes)           ->  full differs, reduced equal,
   reduced = sha(minus writer part)      same mode -> "N by known writer"
                                         else      -> listed, with remedy
```

A second hash with a known writer's own part cut out tells its upkeep apart
from every other change, without keeping any file content.

## Decisions

1. **Writers.** Two writer parts, ported from relais (no shared code). The JSON reducers sort object keys recursively before hashing (relais relies on sorted `Value` keys; this workspace enables `preserve_order`), with a unit case where only key order changes:
   - `claude code plugin refresh`: `installed_plugins.json` without
     `lastUpdated`, `installedAt`, `gitCommitSha`, `version`, `installPath`
     in each `plugins.<name>[i]` (the top-level `version` stays);
     `known_marketplaces.json` without the same fields in each top-level
     entry.
   - `git branch tracking or greengate keys`: the repository's `.git/config`
     without its `[branch "…"]` sections and without the `trusted` and
     `knownidentity` lines of `[greengate]` (not a subsection), and without a
     `[greengate]` header that is then left with no lines. Both are
     cut in one reduced hash, so one command that does both is explained.
     An unclosed section header, or any line ending in a backslash
     (continuation), gives no reduced hash. So does a cut
     section git would not read: a header other than `[branch "name"]` alone
     on its line, or a line in it that is not blank, a comment or `key =
     value` with its quotes closed (unit cases: both stay unexplained).
2. **The snapshot keeps a second hash, never bytes.** `State::File` gains
   `reduced: Option<String>`. The part is declared on the root
   (`Root::Part { path, part }`), not guessed from a file name: the XDG git
   config is also named `config` and gets no part. The full and reduced
   hashes are computed from the same single read. The record header becomes
   `homeprint/2`, so a record the previous binary wrote reads as
   `OtherVersion` (silent), never as a change of every parted file.
3. **A writer is named** only for a path that is a regular file on both
   sides, with the same mode, a different full hash, and equal reduced
   hashes. Added, removed, symlinked, unreadable, over 1 MiB, or unparsable:
   unexplained.
4. **Advice shape**, as relais prints it: unexplained paths first, one line
   each; then `N by known writer: <name>`, one line per writer. The heading
   (`Changed while` or `Could not check while`) is chosen over listed and
   counted changes together. A
   "not checked: over 500 files" note appears only beside an unexplained
   real change. The concurrent-edit sentence and the remedy follow when a
   listed path is a real change, or when nothing is counted. Otherwise the
   advice ends after the count lines (and any unreadable path) with
   `Nothing to restore.`, no remedy and no trailing newline: "restore them
   and rerun" would tell the model to undo Claude Code's or git's own
   write. The remedy's first
   line says `Inspect each listed file`, so counted files are not included.

```text
greenbelay/home-fingerprint-drift: Changed while `cargo test` ran:
  ~/.claude/settings.json (modified)
  1 by known writer: git branch tracking or greengate keys
An edit made at the same time, by you or another session, shows too.
Inspect each listed file …
```

## Non-goals

- No writer for `settings*.json`: that residue is what the check is for.
- Accepted blind spot: a command that changes only a writer's part (a
  repointed `installPath`, a `[branch]` section, a `trusted` line) is counted,
  not listed, even when the command itself wrote it.
- No attribution to the command's or another session's tool calls.
- No change to the watched set, the triggers, or relais.
- No kept section bytes: `.git/config` can hold a token in a remote URL.

## Phases

### Phase 1: name the writers

- `crates/greenbelay-guard/src/home_print.rs`: `WriterPart`, `Root::Part`,
  `State::File.reduced`, the reducers, `homeprint/2` codec,
  `known_writer(before, after, path)`; module docs.
- `crates/greenbelay-guard/src/assertions/home_fingerprint_drift.rs`: split
  the changes into listed and counted; the remedy only when listed.
- `docs/assertions.md`: the Home fingerprint section.
- `CHANGELOG.md`: a `minor:` note under Unreleased.
- `docs/programmes/follow-ups/t10-drift-known-writers.md`: Resolution.

## Verification

- Unit: each writer is named for its own part only (new plugin entry,
  changed `source`, changed `hooksPath`, `greengate.attest`, a `greengate`
  subsection, mode change, unparsable JSON all stay unexplained); branch plus
  `trusted` in one write is explained; XDG git config with a `[branch]`
  change is unexplained; the `homeprint/2` format written out by hand, with a part root whose
  decoded `roots` equal the encoded ones; an unknown part name decodes as
  `Root::File`, not dropped; a
  `homeprint/1` record is `OtherVersion`; the reduced hash survives
  `as_recorded`; the advice order, count line, no remedy when all known
  (also beside a truncated `~/.ssh` or an unreadable file), 80 columns.
- Piloted, release binary, scratch `HOME`, `XDG_CONFIG_HOME` and
  `CLAUDE_CONFIG_DIR`: a `lastUpdated`-only rewrite of a copied
  `installed_plugins.json` between Pre and Post → plugin count line; Pre, `git branch -u` in a scratch
  repository, Post → heading and count line only; a `settings.json` write
  beside it → listed first with the remedy.
- Cost: the check's own PreToolUse and PostToolUse cost, with copies of the
  live `settings*.json` and both plugin JSONs in the scratch config directory
  and a cwd in a repository with branch sections; release binary, paired runs with
  and without a kept snapshot (f08's recipe), p95 ≤ 50 ms, under a scratch
  `CLAUDE_CONFIG_DIR` so the live journal is not written; plus
  `fingerprint_cost_on_this_machine`.
- `cargo test --workspace --locked`, clippy `-D warnings`.

## Outcome

Phase 1 done. Observed on the release binary, scratch `HOME`,
`XDG_CONFIG_HOME` and `CLAUDE_CONFIG_DIR`, copies of the live settings and
plugin files, a repository with 20 tracked branches:

- `lastUpdated`-only rewrite of `installed_plugins.json` → `1 by known writer: claude code plugin refresh`, `Nothing to restore.`
- `git branch --set-upstream-to` between Pre and Post → `1 by known writer: git branch tracking or greengate keys`, `Nothing to restore.`
- `settings.json` write beside a branch change → `settings.json (modified)` first, the count line, the concurrent-edit sentence, the remedy.
- Cost, 120 paired runs, load 6 to 9: PreToolUse p50 1.2 ms, p95 5.4 ms; PostToolUse p50 1.1 ms, p95 5.7 ms. `fingerprint_cost_on_this_machine`: p95 2.4 ms.
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0. `cargo test --workspace --locked`: exit 0; the pre-commit gate, 28 checks passed.
- Differs from Decision 4: `Nothing to restore.` is said only when no path is listed (carried finding); beside an unreadable path the advice ends `Unreadable files were not compared; check them by hand.` (code review).

## Implementation review

- implementation-review: approve (round 3); fixed: Decision 4 note, observed results, `&mut` out-parameter, wildcard arm. opus, ~126k, 164 s.
- backend: approve (delta); fixed: a known writer through the hook, the marketplaces root assertion. sonnet, ~96k, 70 s.
- lang:rust: approve (delta); fixed: header enum, `sort_all_objects`, exhaustive match, exact record lines, name round trip. ~99k, 94 s.
- unix: approve (delta); fixed: docs on when the remedy prints. sonnet, ~102k, 99 s.
- tui: approve (delta); fixed: a next step beside unreadable files; deliberate: lowercase writer name, as relais. ~88k, 75 s.

## Code review

- greenbelay: backend, lang:rust, unix, tui

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=47ba3621cd09 -->
