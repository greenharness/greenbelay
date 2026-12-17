---
status: done
branch: prog/follow-ups/t69-plan-panel-parser-typed-args
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t69-plan-panel-parser-typed-args
plan-id: p-01MA2DGJ2Y9JEKCX9F8FFKJT5Z
---
# plan-panel parser typed arguments

## Review panel

👉 **Decide:** none — approve if one parse loop over one flag table is the right shape.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5).
**Changed by review:** single loop with help inside, error precedence stated, first-line cause and exit codes in usage, observable checks.
**Verdicts:** r1 four approve-with-changes; r2 two approve, two approve-with-changes; 9 carried into implementation (tests for `--rond --help`, `-C -h`, baseline `cmp`, caller grep); words 404 → 620 (×1.53, fixes of unverifiable statements).

## Goal

`greenbelay plan-panel` parses its arguments in one place, from one flag list, into typed values, so `--`, a lone `-` and an unknown flag behave the same on every mode. Ticket t69 of the follow-ups map; no goal anchor, invariant: the seat output and the open-choice JSON (`{"open":"round",...}`, `{"open":"terms"}`) do not change.

## Non-goals

- No change to what any mode prints on success, to exit codes other than the unknown-flag one, or to `plan-review`'s own logic.
- The other follow-ups carried from the seat-prompts plan (brief deadline, SIGPIPE on the open-choice lines, `{shared brief}`) are separate.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: no screen, one stderr line)

## Behaviour

- One table (`PLAN_PANEL_FLAGS`: every flag, boolean or valued, and whether it takes a value) is read by one parse loop. `-h`/`--help` is recognised in that loop, in option position only (a value taken by a valued flag, as in `--terms -h` or `--terms --`, and anything after `--`, is never help); help still wins over every other flag and error. The separate pre-scan help guard is removed. `-C<dir>` and `--name=value` stay valid for valued flags; `--name=value` on a boolean flag is an unknown option.
- `--` ends the options on every path: what follows is an operand, even one starting with `-`, and `--help` after it is not a request for help. A lone `-` is an operand (a plan file named `-`, which then fails to read, exit 1) on every path.
- An unknown option (`--rond`, `-x`) exits 2 with `greenbelay: plan-panel: unknown option <flag>` as the first stderr line, then a blank line and the usage, with or without `--seats`, stdout empty; before this, outside `--seats` it fell through to a read error, exit 1. The usage lists the exit codes (0 ok, 1 runtime, 2 usage, 3 open choice) and says `-` is not stdin.
- `--round` parses into a `Round` (`One` or `Two`) in the parser; a bad value exits 2 as before, with the same wording. Error precedence is unchanged: unknown option, then the mode-conflict checks, then a bad `--round` value (kept as a message until then). `--seats` gathers its inputs into a `SeatsArgs` struct instead of six positional parameters.
- Before the change, grep skills, hooks and docs for `plan-panel` calls that rely on exit 1 for an unknown flag; the result goes in the Observed results.
- Unchanged: every message on a valid command line, the mode-conflict wording, the seat output, the open-choice JSON and the exit 3 on them.

## Phases

- [x] Phase 1 — typed parser, shared flag table, tests: `src/main.rs`, `tests/plan_seats.rs`, `CHANGELOG.md`

## Verification

- `cargo test --test plan_seats --test plan_review` passes, with new tests: `--` then a dash-leading operand and `--` then `--help` on both paths; a lone `-` operand on both paths; an unknown flag exits 2 with and without `--seats`; the existing seat and open-choice tests unchanged and green.
- Observable: `plan-panel --rond x`, `plan-panel -x f` and `plan-panel --seats --rond x` exit 2, cause first on stderr, stdout empty; `plan-panel -- --help` and `plan-panel --seats --round 1 -- --help` take `--help` as the plan file (exit 1, a read error), never help; with a second operand (`-- --help f`) exit 2 `takes one plan file`; `plan-panel -` is a read error, exit 1; `--seats --code-review --round 3` keeps the `--seats excludes` wording; `-Cdir` and `--terms --` parse as before; the seat output and open-choice JSON are pinned by the existing seat tests, which no change touches (a `cmp` against a build of `main` was not run). The PR description notes the unknown-flag exit moving from 1 to 2.
- `cargo clippy` and the repository gate at commit pass.

## Observed results

Input → expected → actual, on the built binary (`target/debug/greenbelay plan-panel …`):

- `--rond x <plan>` → exit 2, `unknown option --rond` first, stdout empty → exit 2, same, 0 bytes. `-x <plan>` and `--seats --rond x <plan>` → same.
- `--rond --help` → help on stdout, exit 0 → exit 0, 5021 bytes of usage.
- `-- --help <plan>` → two operands, never help → exit 2 `takes one plan file`; `--seats --round 1 -- --help` → exit 1, `cannot read --help`; `-` → exit 1, `cannot read -`. No help, no stdin read.
- `--seats --round 1 <plan>` → seat output, exit 0 → 1615 bytes, exit 0. The existing seat, open-choice and brief tests are unchanged and green; the new test `the_parser_reads_dashes_and_unknown_flags_the_same_on_every_path` covers every case above plus `--terms -h`, `--terms --`, `-C -h`, `-Cdir`, `--seats=1`, and the error precedence.
- `--seats --code-review --round 3` → `--seats excludes …`, exit 2 (test); `--round 3` alone → `--round needs --seats`.
- `cargo test --test plan_seats --test plan_review`, re-run after the rebase onto t68: 68 + 10 passed, 0 failed. Clippy and the commit gate passed.
- Caller grep (skills, agents, docs, plugin) for `plan-panel` uses that rely on exit 1 for an unknown flag: none found (the one exit-1 mention in `docs/plan-review.md` is the plan-changed case). Not done: a `cmp` of seat output against a build of `main`; the seat tests pin that output and none changed.

## Decision log

- 2026-12-17 — a lone `-` stays an operand rather than meaning stdin, because `plan-panel` needs the file path (plan-id, sha) and has no stdin mode.

## Implementation review

- implementation-review: r1 approve-with-changes (observed results, tick, phase files, enum arms, names); delta approve-with-changes (wildcard arms); confirming delta approve. Fixed all; candidates fine except two `w`/`p` names, renamed.
- backend: approve; low: comment on `round`, tighter `--terms --`/`-C -h` asserts: done.
- lang:rust: approve-with-changes (stringly flag table → `Switch`/`Valued` enums, exact usage wording asserted); delta approve. `Round` kept as `Result<_, String>` to preserve error precedence; `plan_seats::seats` keeps `u8`: `deliberate: out of scope`.
- unix: approve; the exit 1 → 2 change and `-` as a file name are documented in usage and CHANGELOG.

## Full reviews (reference)

- backend: r1 approve-with-changes (verifiable checks, caller grep, pin wording); r2 approve-with-changes (observed-results home, baseline for byte compare, unknown+conflict test): carried.
- lang:rust: r1 approve-with-changes (one loop, table lists booleans, precedence); r2 approve (`-C -h` test, usage assertion carried).
- tui: r1 approve-with-changes (error line first, `-` not stdin); r2 approve (help streams, `--rond -h` test carried).
- unix: r1 approve-with-changes (single loop, `-C<dir>`, exit codes in usage); r2 approve-with-changes (help-beats-error: implemented as record-first-error-and-keep-scanning).

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,tui,unix body-sha=3f6a821fe283 -->
