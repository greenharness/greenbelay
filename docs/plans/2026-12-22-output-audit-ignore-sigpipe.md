---
status: done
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
- [x] Phase 1 — ignore SIGPIPE and tighten the test: `src/main.rs`, `tests/output_audit_fingerprint.rs`, `CHANGELOG.md`

## Verification
- `cargo test --test output_audit_fingerprint` on the old `main.rs`: 4 of the
  new tests failed, each killed by signal 13 (`status.code()` is `None`); with
  the change all pass (macOS; the `/dev/full` test is Linux-only and runs on CI).
- Real run, built binary, empty transcripts directory, bash:
  `output-audit ... --fingerprint <new file> 2>/dev/null | true; echo ${PIPESTATUS[0]}`
  printed `status=0` and the file held 1 entry in `runs` (before the change a
  closed reader killed it with 141).
- `cargo clippy` and fmt passed in the commit gate; the full workspace suite
  runs in CI.

## Implementation review
- implementation-review: round 1 approve-with-changes (help swallowed errors, stderr discard reasons, plan not closed); Delta: approve-with-changes, only the plan closing, done here.
- backend, lang:rust, unix: round 1 approve-with-changes (help write; one helper; shared builder), Delta approve. tui: approve.
- Carried: no test forces a failed migration; `pipe()` has no CLOEXEC; other SIGPIPE-ignoring commands still use `eprintln!` (reported as a leftover for filing).

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix body-sha=577d01b2875e -->
