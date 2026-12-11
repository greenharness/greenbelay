---
status: active
branch: prog/follow-ups/f50-greenbelay-plan-apply-html-escapes
repos: [greenbelay]
ticket: decisions:follow-ups/f50-greenbelay-plan-apply-html-escapes
---
# plan-apply patch text lands byte for byte, pinned by tests

## Review panel

👉 **Decide:** none — approve if pinning the existing byte-exact behaviour with tests is the fix.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1.

## Picture

```
patch JSON (transcript Patches block | stdin inline) ──serde_json──> String ──splice──> plan
                          no escape or unescape step on this path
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

- greenbelay: lang:rust

## Phases

- Phase 1 — `tests/plan_apply.rs`: three end-to-end tests with `<`, `>`, `&`
  and `=>`: a transcript `Patches:` patch, an inline stdin patch, and an
  old_string holding those characters matching the plan text; each asserts
  the new text is in the plan and none of `&lt;`, `&gt;`, `&amp;` appear.
  One PR, no source change.

## Verification

- `cargo test --test plan_apply markup`: 3 pass.
- Mutation: make `splice` or `patches_in` escape `<` to `&lt;`; the tests fail.
