---
status: done
branch: prog/follow-ups/f364-clear-relay-multiline-prompt-near-miss
repos: [greenbelay]
ticket: decisions:follow-ups/f364-clear-relay-multiline-prompt-near-miss
plan-id: p-01MAG1EH01W5J0TE7MZ8J70K0Z
---
# clear-relay reports a handoff prompt that runs over several lines

## Review panel

👉 **Decide:** none — approve if a silent several-line handoff should say why it did not arm.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:typescript, tui, unix (sonnet), codex.
**Changed by review:** the reason fits both shapes; an indented line counts; one pinned expression.
**Verdicts:** 3 approve, 2 approve-with-changes; 1 carried (toast order in the existing test); words 436 → 543 (×1.25); remove 0, merge 0.
📄 Full reviews: [reviews](2026-12-23-clear-relay-multiline-near-miss.reviews.md)

## Picture

```
answer's tail                        today      after
safe to /clear; next: `go`           arms       arms
safe to /clear; next: go             near-miss  near-miss
safe to /clear; next: `first         silence    near-miss
second`
```

Only the last row changes: a prompt cut over two lines is now reported.

## Goal

An answer that ends with a handoff line whose backticked prompt spans several
lines writes one `near-miss` log entry and shows one toast. It arms nothing.
Today the check reads only the last line, `second`, so nobody is told.

## Non-goals

- The grammar that arms the relay is unchanged: one line, one backticked prompt.
- A handoff line followed by other text stays silent: it may be a quotation.
- A several-line prompt that holds more backticks, or sits in a code fence,
  stays silent: its end cannot be told from a quotation's.

## Code review

- greenbelay: lang:typescript (backend, unix, tui left out: one regular expression and one message in a plugin hook, no command line)

## Behaviour

`nearMiss(answer)` keeps its last-line check first. When the last line does not
open a handoff, it tests the whole answer, trailing blanks removed: a line that
opens `safe to /clear; next:`, then one backtick, then text with no backtick,
then the closing backtick as the answer's last character. The line may
be indented, as the last-line check allows, and the opening backtick may be on
the next line. One expression covers both shapes:
``/(?:^|\n)[ \t]*safe to \/clear; next:(\s*`[^`]*`)$/``, a near miss when its
capture holds a newline. The reason
is `the handoff runs over several lines`, true of both shapes, so the toast
reads `clear-relay: not armed, the handoff runs over several lines`.
The `turn.complete` handler is unchanged: silent when the relay is disabled.

The plugin's version goes from 0.3.0 to 0.4.0. Claude Code caches a plugin by
version, and f70 left it at 0.3.0: the 0.3.0 cached on this machine holds no
near-miss code at all, though 6.32.0 shipped it. Without the bump neither change
reaches an installed session.

## Phases

- [x] Phase 1 — the check, its tests, the version, `docs/rules.md` and the release note: `plugin/clear-relay/hooks/register.ts`, `plugin/clear-relay/hooks/register.test.ts`, `plugin/clear-relay/.claude-plugin/plugin.json`, `docs/rules.md`, `CHANGELOG.md`

## Verification

`claude plugin test plugin/clear-relay` passes with new cases:

- a prompt over two lines, one with a blank line inside, and one whose opening
  backtick is on the line after `next:` each log one `near-miss` with the
  reason, toast it, and arm nothing;
- a complete handoff line followed by a last line that ends in a code span, and
  a several-line handoff inside a code fence, log and toast nothing;
- an indented several-line handoff logs one `near-miss`;
- with `enabled: false`, a several-line prompt says nothing.

The existing test `a line that is not last, an empty or a multi-line prompt do not arm`
changes: its `first`/`second` answer now toasts the new reason, before the empty
and the overlong ones.

The new positive cases fail before the change. `cargo test --test plugin_install`
still passes; it does not read the version. The release is not part of this
plan: once one ships and `greenbelay install --write` has run,
`~/.claude/plugins/cache/greenbelay/clear-relay/0.4.0/hooks/register.ts` must
hold `near-miss`. That check is reported as a follow-up.

## Observed

| input | expected | actual |
| --- | --- | --- |
| `claude plugin test plugin/clear-relay`, old `register.ts`, new tests | the new positive cases fail | 5 fail: the 4 new shapes and the changed existing test |
| the same, new `register.ts` | all pass | 60 pass, 0 fail |
| `cargo test --test plugin_install` | pass | 6 pass |
| a terminal session with `--plugin-dir plugin/clear-relay`, the answer a prompt over two lines | toast and one `near-miss`, nothing armed | toast `clear-relay: not armed, the handoff runs over several lines`; one `near-miss` line with that reason; no clear |
| the same, the answer a complete handoff line then `second line` | silence | no toast, no log |

## Decision log

- The code drops the capture that Behaviour pins: `HANDOFF_AT_END.test(answer.trimEnd())` decides alone. The branch runs only when the last line does not open the handoff, so a match always spans lines.
- In the existing test the new toast comes between the empty and the overlong ones, not before both.

## Implementation review

- implementation-review (opus): approve-with-changes, then the Delta approve-with-changes: docs gap fixed; results and the dropped capture recorded here (94k + 28k tokens, 39 s + 31 s).
- lang:typescript (sonnet): approve-with-changes, then approve: redundant capture removed (42k + 13k tokens, 18 s + 9 s).

<!-- panel: repos=greenbelay reviewers=backend,lang:typescript,tui,unix,codex body-sha=74cb6d5fc04a -->
