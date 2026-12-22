---
status: active
plan-id: p-01MAF3H4J2PVC402M7QWABX1N5
branch: prog/follow-ups/t94-output-audit-ignore-sigpipe
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t94-output-audit-ignore-sigpipe
---
# Output-audit ignores SIGPIPE

## Review panel
👉 **Decide:** none — approve if keeping SIGPIPE ignored for `output-audit`, with no panicking writes, is the right fix.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** every other write in the command stops panicking; the test closes the pipe before the spawn; changelog entry in `CHANGELOG.md`.
**Verdicts:** round 2: 3 approve, 1 approve-with-changes (low); 2 carried (CLOEXEC window, untested migration write); words 265 → 420 (×1.58, all blocking or false-statement fixes); remove 0, merge 0.
📄 Full reviews: [2026-12-22-output-audit-ignore-sigpipe.reviews.md](2026-12-22-output-audit-ignore-sigpipe.reviews.md)

## Picture
```
output-audit: SIGPIPE ignored
  -> write to closed stdout = EPIPE
  -> BrokenPipe arm, sidecar kept, exit 0
```

The picture shows how a closed reader now ends the run.

## Goal
`greenbelay output-audit` exits 0 and writes its `--fingerprint` sidecar when
stdout is closed before its first write. Today `main` restores SIGPIPE's
default disposition for it, so the first write kills the process (141) and its
BrokenPipe branch never runs.

## Non-goals
- No change to any other command's SIGPIPE disposition.
- No change to the audit, the sidecar format or the documented exit codes;
  only a closed reader's status changes (killed by signal 13 to 0).

## Code review
- greenbelay: backend, lang:rust, unix, tui

## Behaviour
- `Sub::OutputAudit` joins the list that keeps SIGPIPE ignored in `src/main.rs`
  (with `Hook`, `Board`, `Suppressions`, `PlanReview`, `Rollup`), and the
  comment there says why: the sidecar is written before the audit is printed.
- `run_output_audit` already treats `BrokenPipe` on the audit write as a quiet
  success. Its other writes (`--help`'s `print!`, the fingerprint note and the
  refusal `eprint!` and the error `eprintln!`s) would panic (101) on a closed pipe once
  SIGPIPE is ignored, so they become `write!`/`writeln!` with `BrokenPipe`
  ignored and the exit code kept. The `migration failed` `eprintln!` in
  `preflight_migration`, which runs first on this path, gets the same change.
- The closed-reader test in `tests/output_audit_fingerprint.rs` uses a
  `closed_stdout()` whose read end is closed before the spawn (the helper in
  `tests/plan_time.rs`, which is also not racy and works on MSRV 1.85), with
  the same environment as `Dir::run`. It asserts exit status 0 (not a signal),
  stderr holding only the `fingerprint ...: baseline written` line, and one
  recorded run. A second test runs `output-audit --help` with a closed stdout
  (exit 0, empty stderr) and a third closes stdout and stderr together
  (exit 0, one recorded run). Two more close stderr only: a usage error
  (`--rebaseline` without `--fingerprint`) still exits 2, and a changed-recipe
  refusal still exits 3. They run on Linux and macOS.

## Phases
- [ ] Phase 1 — ignore SIGPIPE and tighten the test: `src/main.rs`, `tests/output_audit_fingerprint.rs`, `CHANGELOG.md`

## Verification
- `cargo test --test output_audit_fingerprint` fails on the new tests before
  the `main.rs` change (killed by signal 13, `status.code()` is `None`) and
  passes after.
- On a real window, with the built binary in bash:
  `greenbelay output-audit --since <t0> --until <t1> --fingerprint <new file> | true; echo ${PIPESTATUS[0]}`
  prints 0 and the file holds one entry in `runs`.
- `cargo test` reports 0 failed.
<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=577d01b2875e -->
