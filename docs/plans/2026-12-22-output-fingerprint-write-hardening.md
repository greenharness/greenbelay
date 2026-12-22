---
status: done
branch: prog/follow-ups/t96-output-fingerprint-write-hardening
repos: [greenbelay]
ticket: greenbelay:follow-ups/t96-output-fingerprint-write-hardening
plan-id: p-01MAF3S23K8JF8YQRWKCSDGF3N
---

# Output-audit sidecar: typed write errors, symlinks

## Review panel

👉 **Decide:** none — approve if the guard crate may keep this one file write.
📍 greenbelay · 2 phases · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet), codex.
**Changed by review:** exact-text test per error variant; runnable piloted runs; t95 landing order.
**Verdicts:** 5 approve-with-changes, 2 approve; 2 carried; words 450 → 640 (×1.42, fixes to unverifiable claims).

## Picture

```
 today                            after this plan
 -----                            ---------------
 write --fail--> "a string"       write --fail--> WriteError
                      |                           Changed | Damaged
                      v                           Read    | Write
                 main prints it                        |
                                                       v
                                        main prints the same text

 dangling link: write replaces it, today (untested) and after (tested)
```

A failed sidecar write used to reach the caller as text, after this plan it reaches it as a variant.

## Goal

A caller of `Plan::write` can tell a refusal from an I/O failure, and the
dangling-symlink behaviour of the sidecar is held by a test (ticket t96).

## Non-goals

- No change to stderr text, the `write-failed` JSON status or exit codes.
- No file lock (ticket t95). t95 edits the same `Plan::write`: whichever of the
  two merges second rebases, and t95 reports its failures through `WriteError`.
- No move of the sidecar I/O to the binary crate.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: no output change)

## Stock option

None taken: a hand-written enum, as `Error` beside it is; `thiserror` is not a dependency, and two impls do not earn one.

## Behaviour

- `Plan::write` returns `Result<Outcome, WriteError>`. `WriteError` variants:
  `Changed` (another recipe landed, or the sidecar was removed, since `plan`;
  nothing written), `Damaged`
  (the re-read sidecar no longer passes the checks), `Read` and `Write` (I/O,
  with the path and the `io::Error` as `source()`).
- `Display` of each variant is the string returned today, byte for byte, so
  `src/main.rs` compiles unchanged and prints the same.
- `plan`'s `Error` is unchanged: `plan` never returns a write failure.
- A sidecar that is a dangling symlink is replaced by a regular file; its
  target is not created. This is today's behaviour (`canonicalize` answers
  NotFound, `rename` replaces the link), now tested and said in the comment.
- The sidecar I/O stays in `greenbelay-guard`, against the letter of
  `effects.at-the-boundary` (the binary owns I/O): re-read, judge and rename
  are one invariant in `Plan::write`, which t95 will lock, and the crate
  already writes state files (`activity.rs`). The module doc says so.

## Phases

- [x] Phase 1, in `crates/greenbelay-guard/src/output_fingerprint.rs`: add
  `WriteError`, return it from `Plan::write`, extend the module doc and the
  `write_atomic` comments, update the two failure tests to match variants,
  add a test for a sidecar damaged between `plan` and `write` and one for
  `Read` (a directory put at the path between the two), assert the exact
  `to_string()` of all four variants and `source()` on `Read` and `Write`, and
  add the dangling-symlink test (`#[cfg(unix)]`: `symlink_metadata` of the path
  says regular file, and the target does not exist).
- [x] Phase 2, in `docs/programmes/follow-ups/t96-output-fingerprint-write-hardening.md`:
  Resolution (with the one-line reason the sidecar I/O stays in the guard crate)
  and `status = "closed"`.

## Verification

- `cargo test --workspace --all-features` passes and workspace clippy is clean.
- Piloted run of the worktree build: `output-audit --since 2026-12-14T00:00:00Z
  --until 2026-12-21T00:00:00Z --transcripts <empty dir> --fingerprint <dangling
  link>` exits 0 and says `baseline written`; then `test -f <link>`,
  `test ! -L <link>` and `test ! -e <target>` all hold.
- Piloted failure: the same with `--json` and the sidecar in a mode-0500
  directory exits 1, prints the audit with status `write-failed`, and stderr
  says `not recorded (cannot write`.

Observed on tree `77e8a761`, 2026-12-22:

| check | expected | actual |
|---|---|---|
| `cargo test -j 3 --workspace --all-features --no-fail-fast` | pass | exit 0, no failure |
| clippy (commit gate) | clean | 28 checks passed |
| dangling link: exit and stderr | 0, `baseline written` | 0, `baseline written` |
| `test -f`, `test ! -L`, `test ! -e <target>` | all hold | all exit 0 |
| mode-0500 directory, `--json` | exit 1, `write-failed`, `not recorded (cannot write` | as expected |

## Implementation review

- implementation-review: approve-with-changes (opus, 96k, 63 s; Delta 39k, 32 s); plan closing, fixed here.
- backend: approve (sonnet, 71k, 211 s; Delta 22k): the PR body says why the type changes at once.
- lang:rust: approve after Delta (sonnet, 52k): `verified` now returns the reason only, fixed.
- unix: approve (sonnet, 49k, 16 s), no findings.

## Rollback

Revert the merge commit; the sidecar format does not change.

## Decision log

- 2026-12-22: I/O stays in the guard crate, decided-by: agent (ADR-0080).
- 2026-12-22: implemented by hand, not through relais (a few edits in one file).
- 2026-12-22: the carried Codex finding was applied in
  `tests/output_audit_fingerprint.rs` (root probed before the run, `--json` case).

## Full reviews (reference)

Round 1: backend, lang:rust, tui, unix all approve-with-changes (findings applied; tui's
output-wording note deferred: the audit-printed-after notice order, and no remedy
command on a write-time `Damaged`). Round 2: tui, unix approve; backend, lang:rust
approve-with-changes, one shared low: test a sidecar removed between `plan` and
`write` (carried). Codex: approve-with-changes, one medium: the CLI test
`an_unwritable_directory_still_prints_the_audit_and_exits_1` infers root from exit 0;
probe before the run instead and add a `--json` failure assertion (carried).

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix,codex body-sha=569f60c10f35 -->
