---
status: approved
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
1. `shell_word(s)` calls `quote_word(s, cfg!(windows))`. The pure
   `quote_word` keeps the POSIX form, and for Windows leaves a word of
   `[A-Za-z0-9_./\\:-]` bare and else wraps it in `"…"` with `"` doubled.
2. Tests call `quote_word` with both flags: a path with a space and a quote
   in each form; the existing test keeps the host form.
3. CHANGELOG note.

## Verification
`cargo test --workspace`; `cargo check --target x86_64-pc-windows-gnu`.
