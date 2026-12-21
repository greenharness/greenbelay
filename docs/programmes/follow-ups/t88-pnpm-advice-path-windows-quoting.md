+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Quote the pnpm-store-prune advice path for Windows

## Question

The `pnpm-store-prune` advice names greenrack's heal script by absolute path (t82). It is quoted by `shell_word`, which writes POSIX single quotes (`'\''` for an inner quote). A Windows shell does not read that form, so on a Windows host the path the advice prints can be mangled when a space or a quote is in it. The advice should quote the path in a form the Windows shell accepts, as the POSIX form does on macOS and Linux.

## Look at

- `crates/greenbelay-guard/src/rules/pnpm_store_prune.rs`: `shell_word` (line 68), its two uses in the advice text (lines 100 and 305), and the test `a_path_with_a_space_or_a_quote_is_quoted_for_the_shell` (line 316).
- `crates/greenbelay-guard/src/plan_root.rs`: how the greenrack checkout path is resolved, which the advice's path comes from.
- `docs/programmes/follow-ups/t13-owner-off-unix.md`: the earlier Windows-branch change, for the cross-compile check it used.

## Answer looks like

On a Windows host the advice's path is quoted in a form that the Windows shell reads back as the same path, for a path with a space and a quote. A unit test asserts that form for such a path, and the POSIX form stays as it is for macOS and Linux. `cargo test --workspace` passes, and `cargo check --target x86_64-pc-windows-gnu` passes.

## Resolution
gist: on Windows the pnpm-store-prune advice path is double-quoted (`"` doubled), POSIX single quotes stay elsewhere

`shell_word` picks a `Shell` form and `quote_word` writes it; a unit test pins both forms for a path with a space and quotes. `cargo test --workspace` and `cargo check --target x86_64-pc-windows-gnu` pass. Plan: docs/plans/2026-12-21-pnpm-advice-windows-quoting.md.
