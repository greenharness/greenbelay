---
status: done
branch: prog/follow-ups/f570-greengate-probe-gate-defers-to-no-ci
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/f570-greengate-probe-gate-defers-to-no-ci
plan-id: p-01MB8R5ZJMN7AWWSXWAC8CRV45
---
# CI runs the cli-probe the push gate defers

## Review panel

👉 **Decide:** none — approve if a CI step closes the deferral better than a greengate message change, which cannot name greenbelay alone (decided-by: agent (ADR-0080)).
**Changed by review:** the test is scoped to the `rust` job and checks the probe has a program; the step name shows the probe; `GH_TOKEN` is dropped for it; a post-merge log check is added.
📍 greenbelay · 1 phase · 388 words · next: implement Phase 1 and land. Panel: backend, lang:rust, platform, tui, unix (sonnet-5-6).
**Verdicts:** 3 approve, 2 approve-with-changes; 1 carried; words 264 → 388 (×1.47).

## Goal

`greengate.conf` runs `greenspotter-cli-probe` at pre-push, and a busy host defers it "to CI", but no greenbelay CI job ran it, so a deferred probe was lost silently (f364's greenbelay#623). A CI step now runs it on main, so the deferral is true.

## Non-goals

- The deferral text: it is greengate's and generic to every repository, so it cannot say "no CI job runs it" for greenbelay alone. The ticket's recommended message change needs a greengate change and is filed apart; the CI step makes the text correct here, which is the stronger close.
- The probe's own pre-push entry (a vendored greenspotter pack block).

## Code review

- greenbelay: backend, platform (lang:rust, unix, tui left out: a small test that reads committed configuration files, a CI step, no output change)

## Behaviour

- `ci.yaml`'s `rust` job (`full == 'true'`: main, the weekly schedule and `maintenance` pull requests; not `rnd` pull requests) runs `greenspotter cli-probe` right after `sync --check`, with the same checksum-pinned greenspotter binary, in a step renamed `greenspotter sync --check and cli-probe` and invoked through `env -u GH_TOKEN` so the build and the probed binary do not inherit the token. It builds `target/debug/greenbelay` and checks `-h`, `--help`, `--bogus --help`, `--version` and an unknown flag (exit 2). A failing probe fails the job, and `main-tests` needs `rust`.
- `DEFERRED_TO_MAIN` lists the probe, so an `rnd` pull request's note is true.
- `tests/ci_runs_cli_probe.rs` fails when `greengate.conf` no longer declares the probe, when `greenspotter.toml` has no `[[cli.programs]]` entry (`cli-probe` would exit 0 having checked nothing), when the `rust` job of `ci.yaml` (read by `lines()`, from `  rust:` to the next job key) does not run the probe on exactly one non-comment line, or when `DEFERRED_TO_MAIN` does not name `greenspotter cli-probe`.

## Phases

- [x] Phase 1 — CI step and its test: `.github/workflows/ci.yaml`, `tests/ci_runs_cli_probe.rs`

## Verification

- Observed: `greenspotter cli-probe` in this worktree, exit 0, five PASS lines (`-h`, `--help`, `--bogus --help`, `--version` exit 0; `--bogus-flag-for-probe` exit 2).
- Observed: `cargo test --test ci_runs_cli_probe` passes. With the probe line moved from `rust` to `audit` it fails with `the `rust` job must run `greenspotter cli-probe` on exactly one line: []` (exit 101); with the line replaced it fails the same way.
- Read after the merge, in the pull request: main's `rust` job log (pinned greenspotter 0.20.0; an `rnd` pull request skips that job) shows the five PASS lines and the job succeeds within 15 minutes.

## Implementation review

- implementation-review (opus): approve-with-changes; verification recorded, plan closed, wording fixed, merge-time check moved to the pull request; the `continue-on-error` hole is deliberate: not pinned by the test, low, a later edit would show in review. 79k, 29 s.
- code-review backend (sonnet): approve-with-changes, one low (the same hole), deliberate as above. 50k, 23 s.
- code-review platform (sonnet): approve-with-changes, one low (debug build may miss the cache): deliberate: the post-merge log shows the duration, and a key change is filed if it nears 15 minutes. 43k, 22 s.

## Full reviews (reference)

- Round 1: backend, lang:rust, platform, tui, unix all approve-with-changes. Findings: the test matched any job (scope it to `rust`), no post-merge check of the real CI log, "main only" wording, step name hid the probe, `GH_TOKEN` inherited, the probe could check nothing without a `[[cli.programs]]` entry. All applied.
- Round 2: tui, platform, unix approve; backend and lang:rust approve-with-changes with one low finding each (plan numbers in the Code review reason; comment-blind substring checks). The test was fixed; the plan wording is carried into implementation.
- Codex: not run.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,platform,tui,unix body-sha=27216090b795 -->
