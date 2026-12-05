---
status: done
branch: prog/follow-ups/t13-owner-off-unix
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t13-owner-off-unix
plan-id: p-01M93WFWWKS3GM9W498BF17YKM
---
# Owner off unix

## Review panel
👉 **Decide:** none — approve if one platform-aware error string plus an ungated hook test is the whole bet.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5); codex: not installed.
**Changed by review:** Windows compile check added; claims narrowed to no-registered-caller; message gains a next step.
**Verdicts:** round 2 on the final body: 3 approve, 1 approve-with-changes carried (Picture could be `none`); words 248 → 380 (×1.53, wrong or unverifiable statements fixed); remove 0, merge 0.

## Picture

```
owner claim off unix
  before: no Claude Code session above
  after:  owner feature is unix only
hook write off unix
  no record, one work-owner unknown
  (pinned by an ungated test)
```

Only the message changes; the hook path is pinned by a test.

## Goal
`greenbelay owner claim` and `owner release` on Windows say "cannot tell which
session this is: no Claude Code session above this process", which names the
wrong cause: the owner feature finds its caller by walking parent pids
(`own_parent` is `None` off unix), so it is unix only. After this change both
commands say so. A hook write off unix already makes no record and journals
`work-owner unknown` once per session (`claim_worktree` in
`src/hook.rs`); an ungated test pins the no-registered-caller behaviour, which is what off unix reduces to (it runs on the unix host here; whether Windows CI runs it is stated in Verification). Ticket: follow-ups t13.

## Non-goals
- No Windows port of the caller walk; no change to the hook's behaviour.

## Code review
- greenbelay: backend, lang:rust, unix (tui left out: one error line; no ops or CI change)

## Behaviour
- `crates/greenbelay-guard/src/owner/cli.rs`: `no_session_message(on_unix)` picks
  the text; `claim` and `release_command` call it with `cfg!(unix)`. On unix the
  text is unchanged. The off-unix text names the platform and a next step
  (run it on macOS, Linux or WSL; hooks work without an owner), and stays
  short enough to read at 80 columns.

## Phases
- [x] Phase 1 — message in `crates/greenbelay-guard/src/owner/cli.rs`, a unit test of both texts, and `tests/owner_off_unix.rs` (pins `claim_worktree` in `src/hook.rs`, unchanged)

## Verification
- `cargo test -p greenbelay-guard no_session`: both texts, the off-unix one has
  "unix only" and not "no Claude Code session".
- `cargo check --target x86_64-pc-windows-gnu -p greenbelay-guard`: compiles with `cfg!(unix)` false. The hook claim is pinned by the unix run of the test below, not run on Windows.
- Off unix `owner claim` and `owner release` print the message to stderr only and exit with `fail`'s runtime-failure code, not `EXIT_USAGE`; the `cfg!(unix)` call sites are covered by the Windows compile check and review, not a test.
- `cargo test --test owner_off_unix` (ungated, no registered caller, two writes
  in a feature worktree): no `owners` directory, exactly one `work-owner unknown`
  journal line.

## Verification results
- `cargo test -p greenbelay-guard no_session`: ok (Platform::Other has "unix only" and no "no Claude Code session"; Platform::Unix equals the old text).
- `cargo test --test owner_off_unix`: ok (no `owners` directory, one `work-owner unknown` line after two writes).
- `cargo check --target x86_64-pc-windows-gnu -p greenbelay-guard`: ok.

## Decision log
- 2026-12-05 — review replaced the `bool` parameter with `enum Platform { Unix, Other }` (`functions.no-flag-arguments`) and shortened the off-unix text to "the owner feature is unix only (use macOS, Linux or WSL)" so it fits 80 columns after `greenbelay: owner: `; the Behaviour text above predates both.

## Implementation review
- implementation-review (opus): approve-with-changes; bool flag argument fixed (enum), unix text pinned by `assert_eq!`.
- backend, lang:rust (sonnet): approve-with-changes; scratch dir guard added, journal match loosened to substrings.
- unix (sonnet): approve-with-changes; message shortened to fit 80 columns and not repeat the prefix.
- deliberate: no Windows run of `owner_off_unix` (no Windows runner); the call sites rest on the compile check and review.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=483d47095e8b -->
