---
status: done
branch: prog/follow-ups/f50-greenbelay-plan-apply-html-escapes
repos: [greenbelay]
ticket: decisions:follow-ups/f50-greenbelay-plan-apply-html-escapes
plan-id: p-01M9KHWZ9SXZXY7PZ4EFEQHQC2
---
# plan-apply patch text lands byte for byte, pinned by tests

## Review panel

👉 **Decide:** none — approve if pinning the existing byte-exact behaviour with tests is the fix.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5).
**Changed by review:** exact whole-file assertions; literal-entity and escaped-old_string tests; mutation record.
**Verdicts:** round 2: 4 approve; 0 carried; words 266 → 342 (×1.29, test-strength fixes); remove 0, merge 0.

## Picture

```
patch JSON --serde_json--> String --splice--> plan
  (transcript block or stdin)   no escape step
```

The picture shows the patch text going from JSON to the plan with no HTML step in between.

## Goal

The ticket reports `&lt;`, `&gt;` and `=&gt;` in the plan after a
`greenbelay plan-apply` where the patch had `<`, `>`, `=>`. Reading
`plan_apply.rs` (`parse_findings`, `patches_in`, `gather`, `splice`) finds no
escaping: strings go from `serde_json` to the plan unchanged. A probe with
`a < b && c > d { x => y }` through both entry points already lands exactly.
So the escapes come before plan-apply (a reviewer writing `&lt;` into its
Patches block, or a plan that already holds the escaped text, which the
old_string then matches). The fix is to pin the behaviour so a regression
is caught, and to say so.

## Non-goals

No unescaping in plan-apply: it would corrupt a plan that holds a literal
`&lt;`. No change to the reviewer agents.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: no output change)

## Phases

- Phase 1 — `tests/plan_apply.rs`: five end-to-end tests named `markup_*`,
  with `<`, `>`, `&` and `=>`: a transcript `Patches:` patch, an inline stdin
  patch, an old_string holding those characters matching the plan text, and
  a plan holding a literal `&lt;` that an old_string with `&lt;` replaces
  exactly. Each asserts exit 0, an empty stderr, stdout free of `&lt;`,
  `&gt;`, `&amp;`, and the whole plan file equal to the expected string
  (the old text gone). A test with an escaped old_string against a raw plan
  asserts unmatched and the file untouched. One PR, no source change.

## Verification

- `cargo test --test plan_apply markup`: 5 pass (the escaped-old_string
  test is the fifth).
- Mutation, once each in `splice`, `patches_in` and `parse_findings`:
  escape `<` to `&lt;`; the tests fail; the names go in the PR. Making the
  matcher unescape old_string fails the escaped-old_string test.
- Whitespace tolerance in matching (`flatten`) is out of scope.

## Full reviews (reference)

Round 1: backend, lang:rust, tui, unix all approve-with-changes (low to medium: assertion strength, literal entity, mutation record). Round 2: all approve, no patches.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=c46ebe65a5e1 -->
