---
status: done
branch: prog/follow-ups/f511-greenbelay-push-browser-check-login-required
repos: [greenbelay, decisions]
adrs: []
ticket: decisions:follow-ups/f511-greenbelay-push-browser-check-login-required
plan-id: p-01MB77NEFG76SM78P4R0VYMPN0
---

# Login-required browser check is not a check

## Review panel

📍 greenbelay, decisions · 1 phase · 780 words · next: implement Phase 1. Panel: backend (sonnet-5-6).
**Verdicts:** 1 approve; 2 carried; words 530 → 780 (×1.47).👉 **Decide:** none — decided-by: agent (ADR-0080): a login-required report never binds, even with other routes checked.
**Changed by review:** `hand-off:` read as a login signal; scoped re-run advised only when it can render; real-input check added.
Rounds: seats backend, lang:rust, tui, unix (sonnet); codex at its usage limit; 2 carried. Growth ×1.47 is tests and verification.

📄 Full reviews: [2027-01-01-browser-check-login-required-not-bound.reviews.md](2027-01-01-browser-check-login-required-not-bound.reviews.md)

## Picture

```
browser-check report            before       after
url: + routes checked           bound        bound
url: + "login required (<url>)" bound        check=login (advice)
unreachable: <url>              no page      no page
```

Only the middle row changes: a report that stopped at a login no longer binds the pushed tree.

## Goal

`push-browser-check` stops counting a `browser-check` report that says
`not checked: login required (<url>)` as a check of the pushed tree. Today such
a report has a `browser:` and a `url:` line, so a run that reached only a login
page binds the tree and is remembered.

## Non-goals

- A `chrome-pilot` run does not become evidence: its report has another shape
  and it is another agent type. Listed as a follow-up.
- No gate on whether the `hand-off:` is acted on (f322 stands on that); the line
  is only read as a sign that the check stopped at a login.
- No change to the `browser-check` agent in skills, to the rule's default stance
  (`advise`), or to passes already remembered.

## Design

In `crates/greenbelay-process/src/push_browser_check.rs`:

- A report is read as one of three: reached a page, login required, reached no
  page. "Login required" is a report that would reach a page and has, at or after
  its `not checked:` line, an entry starting with `login required` (ASCII case
  ignored). An entry is a line, or a `;`-separated part of one, with the
  `not checked:` prefix, list markers and backticks stripped. So the agent's
  prescribed line matches, in a list too, and `no login required` does not.
  A `hand-off:` line whose value contains `chrome-pilot` or `login required`
  (same stripping and case rule), and does not start with `none`, is login required too, so a reworded `not checked:` entry such as
  `/admin — login required` is still caught.
  Known limit: a paraphrase with `hand-off: none` (`anything behind the
  sign-in`) still passes.
- A bound check of the same tree still wins: any one completed check of the tree
  without that entry passes. Order: bound, login required, unreachable, older,
  missing. A login-required report of another tree still counts as older (`stale`).
- The new standing journals `check=login`. Its advice says the check left a
  route unchecked behind a login, and gives the two ways through: when the
  changed routes render without a login, a new `browser-check` whose brief names
  only those and mentions neither the gated ones nor a login; otherwise the
  plan's `## Browser check` `none: <reason>`. `chrome-pilot` is named for looking
  at the route, and said not to clear the rule. Like the other check standings,
  the advice carries the TREE block alone on its own line and the
  `tree-sha --block -C <path> <rev>` command.

A report that checked some routes and lists one behind a login is refused too:
the gate cannot tell how much was checked, and the second run scoped to the
open routes is the way through. This changes the f322 Resolution's "it passes by
design"; the f511 Resolution records it.

Alternative not taken: refuse only when the final `url:` is the login page. A
redirect's URL does not name itself a login page, so it would be a guess.

## Phases

- **Phase 1** `crates/greenbelay-process/src/push_browser_check.rs` (the three-way reading, the standing, the advice, the module header's account of what is not a check, unit tests: login-only report, list form, the prescribed line with its `; run chrome-pilot` suffix, an entry after another `;` entry, list form with backticks and capitals, `login required` above the `not checked:` line and `no login required` both pass, `hand-off:` with a reworded entry, `hand-off: chrome-pilot with this brief` without the `(login required)` suffix, `hand-off: none`, checked route, login winning over unreachable and older, bound winning in either order), `tests/push_browser_check.rs` (a push after a login-required report is advised with `check=login` and no pass file; a later check of a route that renders binds the same tree), `docs/push-browser-check.md` (binding rules, journal values), `CHANGELOG.md` (a `patch:` note under `## Unreleased`), then `docs/programmes/follow-ups/f511-greenbelay-push-browser-check-login-required.md` in decisions (Resolution, `status = "closed"`).

## Verification

- `cargo test -p greenbelay-process push_browser_check` and
  `cargo test --test push_browser_check`: all pass, the new ones included.
- The built binary's hook, through the integration harness: login-required
  report advised (the advice has the TREE block alone on a line), open-route
  report silent.
- Real input, once on the final tree: `browser-check` on a local page that
  redirects to a login, then the built binary's hook on this session's
  transcript. It would show a silent push and a pass file when the agent's
  wording is not matched. A run on an open page must stay silent.

## Code review

- greenbelay: none — one rule's report parsing, covered by tests
- decisions: none — markdown only

## Verification results

- `cargo test -p greenbelay-process push_browser_check`: 8 passed. `cargo test --test push_browser_check`: 19 passed. The full suite passed in the relais run `run-663f6a1002138-4614`.
- Real input, login page (`/settings` redirects to `/login`), built binary: journal `advise advised … tree=ee49d2b336c8 check=login`, advice with the TREE block alone, no pass file. The installed 6.40.0 on the same run: `bound`, pass file written.
- The agent's real report paraphrased `not checked:` ("the settings page itself could not be reached without signing in"); its `hand-off:` line `chrome-pilot with this brief (login required: /settings)` is what matched.
- Real input, open page `/` on the same tree, run after: journal `bound`, silent, pass file written.

## Implementation review

- implementation-review round 1: approve-with-changes; `value` renamed `hand_off`, doc comment fixed, `hand-off: none` excluded (95k, 32 s).
- Delta: approve-with-changes; results recorded above, Design's `none` exception added here, no new blocker (30k, 22 s).

<!-- panel: repos=greenbelay,decisions adds= reviewers=backend,lang:rust,tui,unix body-sha=d2b95bd8ce9e -->
