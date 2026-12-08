---
status: done
branch: prog/follow-ups/t20-features-block-runner-tidy
repos: [greenbelay]
adrs: [ADR-0093]
ticket: greenbelay:follow-ups/t20-features-block-runner-tidy
plan-id: p-01M99PENQY7KJPMND9VYJVPQN8
---
# Tidy the features block's runner, advice and Ctrl-C

## Review panel

👉 **Decide:** none — approve if an interrupted brief kills greencrag, dies by signal, and each cause advises.
📍 greenbelay · next: implement, one PR, one patch release. Panel: architect, backend, po, tui, unix, rust (sonnet-5-5), codex (gpt-6-astra).
**Changed by review:** signal death really happens; inherited ignores kept; the stderr line never lies or blocks.
**Verdicts:** fresh panel (person's reset), all six on this body: 4 approve, 2 approve-with-changes; 7 carried; words 1091 → final ×1.2.
📄 Full reviews: [reviews](2026-12-08-features-block-runner-tidy.reviews.md)

## Picture

```
 today
 Ctrl-C --> greenbelay dies
            greencrag (own group) --> runs on until its deadline

 after this plan
 Ctrl-C --> greenbelay handler --kill group--> greencrag stops
                  |
                  `--> stderr line, dies by the same signal
```

An interrupt used to stop only greenbelay; after this plan it stops the
greencrag child too.

## Goal

Three low findings from PR #400 (6.25.0 features block), none blocking:

1. The bounded child runner lives in `review_brief.rs`, and `features_block.rs`
   imports it back. It moves to its own module that both use.
2. `Degrade::next_step` gives the same install advice for every cause. Each
   cause gets its own advice, with a test each.
3. When the brief is interrupted, a greencrag child (started in its own
   process group, so the terminal's SIGINT never reaches it) keeps running.
   The child is killed before greenbelay dies, and a test pins it.

## Behaviour

- `review-brief` output on success is unchanged. A degraded notice's fix line
  differs per cause. A failed `show` keeps its gap line (cause, then "read
  features/ by hand") and prints no per-cause advice.
- An interrupted brief (SIGINT, SIGTERM or SIGHUP) kills a live greencrag
  group, prints `greenbelay: review-brief: interrupted; greencrag stopped` to
  stderr (`greenbelay: review-brief: interrupted` when no group was live), and
  dies by that signal (shell status 130, 143, 129). No partial brief is
  printed.
- The runner keeps its contract and error texts.
- `REVIEW_BRIEF_USAGE` states the death by signal.

## Design

### 1. Module move

`crates/greenbelay-process/src/bounded_run.rs` takes `RunSpec`, `RunError`
(with `Display`), `RunAnswer` (today `GreentopoAnswer`, the return type of
`run_spec`), the poll interval (today `GREENTOPO_POLL`, so the module never
imports back from `review_brief`), `drain`, `run_spec`, `no_program_on_path`
and the registry of step 3. `review_brief.rs` keeps `run_bounded_for`.
`lib.rs` declares `pub mod bounded_run;` (`src/main.rs` is another crate and
calls the handler installer); the runner types stay `pub(crate)`.

### 2. Advice per cause

`next_step` becomes a `match` over the eight `Degrade` variants. Each string
starts with a verb, ends with "then rerun `greenbelay review-brief`" where a
rerun helps, and is written out in the code before the tests are. "Run it by
hand" below means `greencrag for --json -- README.md` (checked against
greencrag 0.1.0; a path is required).

- `NotInstalled`: put greencrag on PATH or set `GREENBELAY_GREENCRAG=<path>`.
- `Unrunnable`: set `GREENBELAY_GREENCRAG` to a runnable greencrag, or unset
  it to use the one on PATH.
- `Exit`: fix what greencrag reported; if it printed nothing or died by a
  signal, run it by hand.
- `Timeout`: greencrag did not answer within the `secs` field (not a literal);
  run it by hand under `time` to see where it stalls.
- `Deadline`: rerun. This arm only completes the `match`: only a `show` hits
  it, and a gap line prints the cause alone. Its cause line is unchanged.
- `Io`: greencrag's pipes failed; if it recurs, run it by hand.
- `BadJson`: check `GREENBELAY_GREENCRAG` names greencrag and not another
  program.
- `UnknownSchema`: upgrade whichever of greencrag and greenbelay is behind.

The literal `GREENBELAY_GREENCRAG=<path>` appears only for `NotInstalled`.
Tests: one unit test per variant in `features_block.rs` asserting its exact
advice, that the eight differ, and the literal's rule; `Exit` is tested with
and without stderr. `assert_degraded` in `tests/review_brief.rs` requires that
literal for every cause today; it takes the expected advice instead.

### 3. Interrupted brief kills its greencrag child

- `bounded_run` keeps one struct of three atomics (live group id, a spawning
  flag, the pending signum), all `SeqCst`; production uses a single static.
  `run_spec` calls are sequential. With `own_group` it sets the flag, spawns,
  stores the group id, clears the flag, then, if a signal is pending, kills its
  group and runs `die_by(signum)`. A failed spawn clears the flag and checks
  the pending signal too, before returning its error. The handler stores the
  pending signum before it reads the flag, so a handler on another thread
  cannot record it after the check; inside the window it then returns. The
  struct's methods return the signum to die by, so unit tests drive a local
  instance through the window and the failed spawn without raising or sharing
  state.
- The slot is cleared (compare-and-swap) after the readers drain, so a
  grandchild still holding a pipe is killed too, and by a guard on every return
  path. The window between the group emptying and the clear (pgid reuse needed
  to matter) is accepted.
- `install_interrupt_handler(...)` (`cfg(unix)`; a no-op elsewhere) sets
  SIGINT, SIGTERM and SIGHUP handlers, leaving any inherited as `SIG_IGN`
  ignored (`nohup`, background jobs). The caller passes the two stderr texts,
  so `bounded_run` names no command or tool.
- The handler kills a live group with
  `greenbelay_guard::git::kill_process_group`, ignores SIGPIPE (a closed stderr
  must not change the death signal), writes the text for what it did with
  `write(2)` only if `poll` with a zero timeout says stderr is writable (a full
  pipe with a stalled reader must not block the death; the line is
  best-effort), resets the signal to default, re-raises it and returns: the
  signal is blocked inside its handler, so it is delivered on return and the
  parent sees death by signal (`_exit(128+n)` only if `raise` fails). `signal`,
  `raise`, `poll`, `write` and `_exit` are local `extern "C"` declarations with
  SAFETY comments.
- `src/main.rs`'s `run_review_brief` calls it first. `quiet`'s handler is
  unaffected.

Tests (integration, `tests/review_brief.rs`, unix), for SIGINT, SIGTERM and
SIGHUP, each reset to default in the spawned child: the fake greencrag `for`
writes `$$` to a temp file, `mv`s it to the pid file, then `exec sleep 30`. The
test spawns `greenbelay review-brief`, waits at most 5 s for the pid file
(retrying on empty), signals the greenbelay pid only, asserts
`ExitStatusExt::signal()` is that signal with the stderr line and an empty
stdout, then polls at most 5 s until the fake pid is gone (a zombie counts as
gone). A drop guard kills the fake's group if the test fails. Run against the
unchanged tree, the fake survives. One more case: with
stderr a full pipe that nothing drains, a signalled brief still dies by that
signal within 5 s.

## Non-goals

- The `quiet` subcommand's own handler.
- Other children. greentopo, greenspotter and gh get the terminal's SIGINT; a
  bare SIGTERM leaves them. Bounded git calls lead their own group, so an
  interrupt does not reach them; they finish on their own.
- Windows: no handler and no test.
- Changing greencrag's deadline or the 10 s budget.
- t22's `programme.rs` and `preview.rs` tidy, owned by a sibling session.

## Code review

- greenbelay: backend, lang:rust, architect, unix, tui

unix covers the signal handler and the process group; tui the advice and the
interrupt line.

## Verification

- `cargo test -p greenbelay-process` passes: eight `next_step` tests and the
  slot's window and failed-spawn tests among them.
- The whole `cargo test --test review_brief` passes, the three interrupt cases
  among them.
- Manual: `greenbelay review-brief` against the fake greencrag, SIGINT then
  SIGTERM sent to it: shell status 130, then 143, and `ps -p` on the pid the
  fake recorded shows no live process (`exec sleep` drops the fake's name).
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`
  and the commit gate (workspace tests) pass.
- Ship as the next greenbelay patch release, its changelog line naming the
  per-cause advice and the interrupted-brief behaviour. Roll back if an
  interrupted brief leaves a greencrag running or exits normally; after the
  release, repeat the manual check on the installed binary.

Observed before the push:

- `cargo test -p greenbelay-process --lib -- features_block bounded_run`: 33
  passed, the per-cause advice and four slot tests among them.
- `cargo test --test review_brief`: 64 passed. Its seven interrupt cases:
  SIGINT, SIGTERM, SIGHUP, drain grandchild, idle line, ignored SIGHUP, full
  stderr.
- Mutations: with the handler not installed, five of the then six interrupt
  cases failed; with the `poll` guard removed, the full-stderr case failed.
- Manual, stderr on a pseudo-terminal, fake greencrag: SIGINT gave shell status
  130, SIGTERM 143; both printed the `greencrag stopped` line, left no live
  fake and wrote 0 bytes to stdout.
- Clippy with `-D warnings`, `cargo fmt --check` and the commit gate (28
  checks) passed. Windows clippy got no host slot; CI's test matrix covers it.

## Implementation review

- implementation-review: approve-with-changes twice; round 1 fixed. deliberate: no `holds-until:` prefix on the Slot's stated spawn window (opus, 186k, 201 s).
- backend, architect, unix, tui: approve on delta; round 1 fixed, `pin_check` wrapper deliberate (follow-up). sonnet, 428k, 355 s.
- lang:rust: approve-with-changes; round 1 fixed. deliberate: `Program` stays `pub` beside `Degrade` (sonnet, 123k, 134 s).

## Decision log

- 2026-12-08: the handler lives in the greenbelay process, because the child
  is in its own group and only the parent knows its id.
- 2026-12-08: code review split the `Exit` advice (silent or signalled: run it
  by hand; else fix what it reported) and shell-quotes the program in it.
- 2026-12-08: SIGQUIT stays outside the three signals; a Ctrl-\\ still leaves
  greencrag running.

## Outcome

`bounded_run` holds the runner and the interrupt handler, each degrade cause
has its own advice, and an interrupted brief stops greencrag and dies by the
signal. Ships as the next patch release.

<!-- panel: repos=greenbelay adds=lang:rust reviewers=architect,backend,lang:rust,po,tui,unix body-sha=15b17d3d3472 -->
