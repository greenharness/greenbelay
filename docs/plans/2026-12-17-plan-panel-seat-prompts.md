---
status: done
branch: prog/mechanical-verbs/t11-plan-panel-seat-prompts
repos: [greenbelay]
adrs: []
ticket: decisions:mechanical-verbs/t11-plan-panel-seat-prompts
plan-id: p-01MA1FJ8G3QJVXMMNX70P4PFPD
---
# plan-panel prints the seat prompts and the shared brief

## Goal

G3 of the mechanical-verbs programme: plan-review bookkeeping needs no hand-assembled seat prompts. Invariant: the verb takes no judgement; the round and the brief's key terms stay with the agent, and when it does not give them the verb prints the open choice instead of guessing.

`greenbelay plan-panel --seats` prints, per seat the panel needs, the review block (what `plan-sha --block` prints, with the seat's `--lang` and `--slice`), the round line and the fixed prompt tail. `--brief` prints the shared brief.

## Non-goals

- `--write-comment` and `plan-review section` stay with t12 and t13; the release is t14's, the skills prose t15's.
- The round-2 findings, the plan diff and the design-system lookup run stay the agent's: the verb prints a line naming each.
- No change to which seats the panel needs or to what the hook accepts.

## Picture

none: adds flags to an existing verb; no new flow between components.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: text on stdout, no screen)

## Behaviour

- `plan-panel --seats --round <1|2> [--brief --terms <words>] <plan.md>`. It excludes `--code-review` (exit 2). `--brief` and `--round` need `--seats`; `--terms` needs `--brief`; each exit-2 message names the flag and the fix. `--terms` takes `--terms=x` and `--terms x`, and a value that starts with `-`. `PLAN_PANEL_USAGE` documents the flags and exit 3.
- Seats, agents, `--lang` and `--slice` come from `panel()`, `agent_for` and `Panel.sliced`, the same path `plan-panel` prints; the block is `plan_review::block`, with the slice note shared with `plan-sha`.
- Output: one section per needed seat, in the order `plan-panel` lists them. A section starts with the line `=== <agent> [--lang l] [--slice role] ===` (seat headers are these lines; the brief's own header is `=== shared brief ===`; any block or brief line that would match `^=== .* ===$` is printed indented by two spaces, so a splitter sees only the verb's own headers), then the block lines exactly as `plan-sha --block` prints them for that seat, then `Round N.`, then, only with `--brief`, the literal line `{shared brief}` (the slot where the agent pastes the brief), then the fixed tail `Read the plan at the block's path. Open at most 10 more files or 1,500 lines. Follow your output contract.` Round 2 prints that tail and then `Add: that reviewer's round-1 findings and the diff of the plan since round 1. Answer resolved / not resolved / new blocker for each.`
- With `--brief`, the shared brief is printed first, once, under `=== shared brief ===`: the panel's first line; each repository's top level (`git ls-tree --name-only origin/HEAD`); the decisions (`greentopo relevant --text "<plan title> <terms>"` then `greentopo resolve` of each key it names, the first verdict line each); the files the Phases name, with line counts, read only inside the plan's repositories; and a line naming the design-system lookup when a ui seat is needed and the agent is installed. The text is a function of the plan, the repositories' `origin/HEAD` and greentopo's answers at that moment.
- Every external command (`git`, `greentopo`) is an argv spawn with no shell, stdin null and a 10 s deadline per command (a named constant), through `bounded_run`; the brief resolves at most 20 keys and counts lines only in files up to 1 MiB, and a cap hit prints `unavailable: <source>: truncated`; the terms are never put in a shell string. A source that is absent, times out, exits non-zero or prints nothing parseable gives one `unavailable: <source>: <why>` line in the brief and one stderr line, and never fails the verb.
- Order of checks: usage errors (exit 2); then `panel()`, which `plan-panel` already runs and which assigns the plan-id once (already so today; not changed here), so a plan with an id is not rewritten; then a panel needing no seat (`panel=current`) prints nothing on stdout, one stderr line, exit 0; then the `round` open choice, `{"open":"round","suggest":1|2}` (1 for `panel=full`, else 2); then the `terms` open choice, `{"open":"terms"}`. An open choice prints that one JSON line on stdout, a stderr line with the full rerun command (`greenbelay plan-panel --seats --round 2 <plan.md>`, or with `--terms "<words>"`), and exits 3; only the first is printed. A round other than 1 or 2 exits 2 (no round 3).
- The output carries no ANSI escapes; a test checks for `\x1b`.
- Exit codes follow `plan-panel`: 1 plan unreadable, 2 usage, 3 open choice. A closed stdout (EPIPE) ends the verb quietly.

## Phases

- [x] Phase 1 — the flags (usage text, parsing, exit-2 messages), the seat prompts and the brief, with tests: `src/main.rs`, `crates/greenbelay-process/src/plan_seats.rs`, `crates/greenbelay-process/src/plan_review.rs`, `crates/greenbelay-process/src/lib.rs`, `tests/plan_seats.rs`.

## Verification

- `cargo test --test plan_seats`, with a stub `greentopo` (through its env override) and fixture repositories made by `git clone` of a local origin (so `origin/HEAD` is set; one test unsets it and expects an `unavailable:` line), never the real tools: a recorded plan with `panel=full` prints one section per seat, each header equal to a `plan-panel` seat line and each block equal to `plan-sha --block` for that seat, for round 1 and round 2.
- `--brief` run twice over the same plan prints identical text; with greentopo absent, a missing repository and a missing named file, it prints `unavailable:` lines and exits 0.
- Open choices: no `--round` and no `--terms` print only the round line, exit 3, and leave the plan file byte-identical on a plan that has its plan-id; `--brief` with `--round` and no `--terms` prints the terms line.
- A Phases path `../outside.rs` and a symlink leaving the repository print `unavailable:` lines with none of their content, exit 0. Stub greentopo output containing `=== x ===` leaves exactly one header line per seat, plus the brief header under `--brief`. A stub that sleeps past an env-shortened deadline gives an `unavailable:` line within the deadline plus 1 s.
- `--round 3`, `--seats --code-review`, `--terms` without `--brief` exit 2; a `panel=current` plan with `--seats` prints nothing and exits 0.
- `plan-panel --seats --round 1 plan.md | head -1` leaves no stderr noise.
- `cargo test --test plan_seats` and the repository's pre-push gate exit 0 on the commit.

## Observed results

- `cargo test --test plan_seats` (6 tests) and the full `cargo test` pass; clippy `--all-targets` clean.
- Seats: headers equal the `plan-panel` seat lines; each section holds the block `plan-sha --block` prints for that seat; round 2 adds the `Add:` line after the fixed tail.
- Open choices: `{"open":"round","suggest":1}` and `{"open":"terms"}`, exit 3, plan file byte-identical on a second run; the stderr line gives the rerun command.
- Brief: identical twice over the same plan with a stub greentopo; gaps for greentopo absent, a hung greentopo (deadline shortened by `GREENBELAY_BRIEF_DEADLINE_MS`), `origin/HEAD` unset, a missing named file and a symlink leaving the repository.
- Closed stdout: killed by SIGPIPE or exit 0, stderr empty; any other write error is exit 1.
- Not tested: `panel=current` (needs a recorded review baseline), the hostile `=== x ===` stub end to end (a unit test covers `defuse`). A named path of `../x` is never taken from the Phases by `named_paths`, so only the unit test covers `inside`.
- Departures: `greentopo relevant` is asked for `--top 20`; the TTY progress line was declined, one plain stderr line `brief: gathering decisions` is printed instead.

## Implementation review

- implementation-review (opus): approve-with-changes, 1 blocking 2 high fixed (stdout write errors, the missing-file gap, this plan's ticks); the `-h` value, dead cap and vacuous block test fixed.
- code-review backend, lang:rust, unix: approve-with-changes; fixed: seat blocks defused, unparseable greentopo output is a gap, FIFO/size guard on counted files, unknown options exit 2, flag dispatch by `match`. Carried as deliberate: `Result<_, String>` errors follow `plan_review`; no total brief deadline beyond 10 s per command.

- Final tree df72afeb, profiles built from `review-brief`: backend, lang:rust, unix each approve-with-changes, no rework. Carried as `deliberate: follow-up`: a total deadline for the brief (each command has 10 s), a typed `Round` and `SeatsArgs`, `--` handling and a lone `-` in plan-panel's parser (the non-seats path is the same), the two open-choice `println!` lines (the binary dies on SIGPIPE), `{shared brief}` not defused, a read error reported as `not found`, a key starting with `-` in greentopo's output. The implementation-review delta's low note (the cap test's stub ignores `--top`) is carried the same way.

<!-- panel: repos=greenbelay -->
