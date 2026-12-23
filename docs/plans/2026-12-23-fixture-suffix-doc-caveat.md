---
status: done
branch: prog/follow-ups/f369-greenbelay-fixture-suffix-doc-caveat
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/f369-greenbelay-fixture-suffix-doc-caveat
plan-id: p-01MAH8JYWSKWBHSXDXXD6ZQTRZ
---
# The test-path doc names the fixture caveat

## Review panel

👉 **Decide:** none: approve if naming both suffixes in the comment is enough.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** a grep checks that the caveat is in the doc comment. ⚠ codex: usage limit, twice.
**Verdicts:** 3 approve, 1 approve-with-changes (approve on delta); 0 carried; words 212 → 230 (×1.08).

## Picture

```
today   "A component named `*.spec.tsx` is misread as a test;
         no repository here names one so."
          -> says nothing of `*.fixture.tsx`, which is misread too

after   "A component named `*.spec.tsx` or `*.fixture.tsx` is misread
         as a test; no repository here names one so."
```

The one changed sentence, before and after.

## Goal

A reader of `is_test_path`'s doc comment learns that both filename suffixes
can misread a real component, so that its change skips the push preview.

## Non-goals

- No change in behaviour: which paths count as test code stays as it is.
- Narrowing `*.fixture.*` to a fixtures directory is not done here
  (decided-by: agent (ADR-0080): keep the rule; no component under
  `~/Developer` is named `*.fixture.{tsx,jsx,vue,svelte,css}`).
- No release note: nothing a user can see changes.

## Code review

- greenbelay: lang:rust (backend, unix, tui left out: a doc comment only)

## Behaviour

In `is_test_path`'s doc comment, the last sentence names `*.fixture.tsx`
beside `*.spec.tsx`, and the comment's lines are re-wrapped. Nothing else
changes.

## Phases

- [x] Phase 1: the doc comment, `crates/greenbelay-process/src/preview.rs`

## Verification

- `git diff` shows only `///` lines of `is_test_path` changed.
- `grep -n 'fixture\.tsx' crates/greenbelay-process/src/preview.rs` lists a `///` line of `is_test_path`'s doc comment (today it lists none there).
- `cargo test -p greenbelay-process preview` passes, unchanged.
- `cargo fmt --check` passes.

## Observed

| check | expected | actual |
| --- | --- | --- |
| `git diff` of `preview.rs` | only `///` lines of `is_test_path` | 2 lines out, 2 in, all `///` |
| `grep -n 'fixture\.tsx' …/preview.rs` | a `///` line of the doc comment | one match, that line |
| `cargo test -p greenbelay-process preview` | pass | 23 passed, 0 failed (before the rebase onto f372) |
| `cargo fmt --check` | pass | exit 0 (before the rebase) |

## Implementation review

- implementation-review (opus): approve-with-changes; results recorded and Phase 1 ticked; 61k tokens, 47 s.
- lang:rust (sonnet): approve; 37k tokens, 9 s.

## Full reviews (reference)

- backend, round 1: approve-with-changes; low: no check that the caveat was added (accepted). 17.8k tokens, 12 s. Round 2: approve, 13.6k, 7 s.
- lang:rust: approve, no findings. 21.7k, 40 s.
- tui: approve, no findings. 11.4k, 7 s.
- unix: approve, no findings. 16.9k, 33 s.
- codex: exit 1, usage limit, on both launches.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=208b640b74f5 -->
