---
status: done
branch: prog/follow-ups/t88-pnpm-advice-path-windows-quoting
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t88-pnpm-advice-path-windows-quoting
---
# pnpm-store-prune advice quotes the path for Windows

## Goal
On a Windows host the advice's heal-script path is quoted in a form the
Windows shell (cmd and PowerShell) reads back as the same path; the POSIX
form stays on macOS and Linux.
decided-by: agent (ADR-0080): double quotes on Windows, since `'` is not a
quote in cmd and a Windows file name cannot hold `"`; a `"` is doubled.

## Non-goals
- No change to the matcher, the stance or the unresolved text.
- No PowerShell `$`/backtick escaping: double quotes expand them there.

## Steps
1. `shell_word(s)` calls `quote_word(s, Shell::Windows)` on Windows and
   `Shell::Posix` elsewhere. The pure `quote_word` matches on `Shell` and keeps the POSIX form, and for Windows leaves a word of
   `[A-Za-z0-9_./\\:-]` bare and else wraps it in `"…"` with `"` doubled.
2. Tests call `quote_word` with both `Shell` variants: a path with a space and a quote
   in each form; the existing test keeps the host form.
3. CHANGELOG note.

## Verification
`cargo test --workspace`; `cargo check --target x86_64-pc-windows-gnu`.

Observed: `cargo test --workspace` all ok (guard `pnpm_store_prune` tests incl.
`a_windows_path_is_double_quoted_and_a_posix_one_single_quoted`); `cargo check
--target x86_64-pc-windows-gnu --workspace` finished, exit 0. The host-form
test's Windows arm runs only on a Windows host; the pure test covers both
forms on every host. cmd's `%VAR%` inside double quotes is not escaped (a
`%` in a checkout path is out of scope, as the PowerShell `$` case is).

## Implementation review
- implementation-review round 1: approve-with-changes; exhaustive `match`, `word` name and plan text fixed; `%` in cmd deliberate: out of scope.
- delta: approve; round-1 findings resolved, plan wording fixed.
