---
status: done
branch: prog/follow-ups/t82-pnpm-heal-advice-absolute-path
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t82-pnpm-heal-advice-absolute-path
plan-id: p-01MABJW3FBRR09EG7J9G2YBC7C
---
# pnpm-store-prune advice names an absolute heal path

## Review panel
👉 **Decide:** none — approve if resolving greenrack through the moved plan-review resolver is the right fix.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, unix, tui, architect, po (sonnet-5-5).
**Changed by review:** resolver moves into guard (no dependency cycle); shell quoting and lazy resolve; end-to-end check from another repository.
**Verdicts:** round 1: 1 rework, 1 rework, 4 approve-with-changes; final: lang:rust approve, backend approve-with-changes (cwd finding carried: `Input` carries no cwd, so the hook's process cwd, which is the session cwd, is used; verified at implementation); words 201 → 570.
📄 Full reviews: findings recorded in the ledger (`greenbelay plan-review`); not kept as a sidecar for this small plan.

## Goal
The `pnpm-store-prune` remedy says "from the greenrack checkout" with no
path, so a session in another repository cannot run the heal script. The
advice should name `node <greenrack>/scripts/pnpm-store-heal.mjs` resolved
from any repository.
decided-by: agent (ADR-0080): resolve the way plan review resolves `repos=`
names (`greenbelay.plan-review.greenrack.path`, else
`<plan root>/greenrack`, plan root from `$GREENBELAY_PLAN_ROOT`, global
`greenbelay.plan-review.root`, else the parent of the current repository's
main checkout), and name the path only when the script exists there. When it
cannot be resolved the advice keeps today's words plus how to set the path.

## Non-goals
- No change to the heal script, the rule's stance or its matcher.

## Steps
1. `greenbelay-guard` cannot depend on `greenbelay-process`, so the root
   resolution moves down, unchanged in behaviour: `explicit_root`,
   `pick_explicit` (`pub(crate)`) and its tests, `fallback_root`,
   `resolved_root`, `locate`, the `RootSource` enum, `ROOT_REMEDY`, the
   `env_root!`/`git_key_root!` macros (rewritten to `crate::` paths) and the
   `ENV_ROOT`/`GIT_KEY_ROOT` names go into a guard module `plan_root`
   (`crates/greenbelay-guard/src/plan_root.rs`); `plan_review.rs` re-exports
   them with `pub use`, so process callers stay as they are. The rule calls the
   moved `locate(&root, "greenrack")` (per-name `greenbelay.plan-review.greenrack.path`,
   else `<root>/greenrack`) and does not reimplement it.
2. In `crates/greenbelay-guard/src/rules/pnpm_store_prune.rs`, `REMEDY`
   becomes a runtime `String`. A pure `remedy_for(root: Option<&Path>)` joins
   `greenrack`, checks `scripts/pnpm-store-heal.mjs` exists and builds the
   text; a thin `resolve()` calls `resolved_root`/`locate`. It runs only after
   `is_prune` matched (at most three git subprocesses), against the session
   cwd (verify the hook inherits it, else pass the payload cwd to
   `fallback_root`); any failure, a path that is not valid UTF-8 or holds a
   newline gives the unresolved text, never an error or output. The directory is
   single-quoted (`'` becomes `'\''`) when it holds anything outside
   `[A-Za-z0-9_./-]`. Each command is on its own indented line, labelled
   "(dry run)" for `node <dir>/scripts/pnpm-store-heal.mjs --check` and
   "(apply)" for the same without `--check`. The unresolved form keeps
   today's words, says which directory was tried when one lacked the script,
   and gives one pasteable line,
   `git config --global greenbelay.plan-review.greenrack.path <absolute-path-to-greenrack>`.
3. Tests, with no `set_var`: `remedy_for` takes the root, so tempdir tests
   call it directly (script present gives the absolute path; script absent, a
   root without `greenrack`, and a configured non-directory give the unresolved
   text; a directory with a space and one with a single quote are quoted; the
   path line has no inserted break); the unit tests call `remedy_at` (no host git config); the resolved remedy lacks the bare phrase "from the
   greenrack checkout"; a non-matching command does not fire; the
   existing `plan_review` tests pass unchanged.
4. CHANGELOG note.

## Phase 1: the advice
`crates/greenbelay-guard/src/plan_root.rs`, `crates/greenbelay-process/src/plan_review.rs`,
`crates/greenbelay-guard/src/rules/pnpm_store_prune.rs` and `CHANGELOG.md`, as in Steps.

## Verification
`cargo test -p greenbelay-guard pnpm_store_prune`, then `cargo test --workspace`.
Input → expected: a tempdir greenrack with the script, the pure remedy run from
that directory gives `node <tmp>/scripts/pnpm-store-heal.mjs --check`; no script
gives the text naming `greenbelay.plan-review.greenrack.path`.
End to end: a `pnpm store prune` hook payload, cwd in another repository,
`GREENBELAY_PLAN_ROOT=<tmp>` holding `greenrack/scripts/pnpm-store-heal.mjs`,
gives a denial containing `node <tmp>/greenrack/scripts/pnpm-store-heal.mjs --check`;
with the script removed it names the `git config --global` line. The pasted
`--check` command from another repository runs the script.

## Code review
- greenbelay: backend, lang:rust, unix, tui, architect

## Observed
- `cargo test -p greenbelay-guard pnpm_store_prune` and `cargo test --workspace`: ok.
- End to end, built binary, hook payload `pnpm store prune` with cwd in an unrelated repository: with `GREENBELAY_PLAN_ROOT=/tmp/t82e/root` holding `greenrack/scripts/pnpm-store-heal.mjs`, the denial reads `(dry run) node /tmp/t82e/root/greenrack/scripts/pnpm-store-heal.mjs --check` and the `(apply)` line; with no plan root, it names the directory it looked in and the `git config --global greenbelay.plan-review.greenrack.path <absolute-path-to-greenrack>` line.
- The hook uses its process cwd (`Input` carries none); deliberate: the harness starts hooks in the session cwd.

## Implementation review
- implementation-review: round 1 approve-with-changes, Delta approve; tests hermetic, `--check` asserted, one `root`; candidates all fine.
- backend, lang:rust, unix: Delta approve; tui approved in round 1; architect Delta approve-with-changes.
- architect's comment placement above `remedy_for`: deliberate: wording, after the Delta. Payload cwd: deliberate: `Input` carries none.

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,unix,tui,architect,po body-sha=e3cfa8ec1453 -->
