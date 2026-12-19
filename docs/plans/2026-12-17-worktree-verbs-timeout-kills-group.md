---
status: done
branch: prog/follow-ups/t65-worktree-verbs-timeout-kills-direct-child-only
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t65-worktree-verbs-timeout-kills-direct-child-only
plan-id: p-01MA1WE0MHKB66SMHQSQWXQCM3
---
# worktree verbs: a timeout kills the child's whole process group

## Review panel

👉 **Decide:** none — approve if fetch, board and cleanup in their own groups, with a signal handler that kills the live group, beat keeping direct-child kills.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5), codex.
**Changed by review:** stderr interrupt line named (idle empty); SIGINT integration tests for start and finish; cleanup calls also bounded after the leader exits (Codex).
**Verdicts:** r1 four approve-with-changes; r2 rust, unix approve, backend, tui approve-with-changes; codex 1 high applied; 6 carried; words 553 → 806 (×1.46, a high finding and fixes of wrong statements); remove 0, merge 0.

## Picture

```
greenbelay worktree start|finish
  |-- fetch 60 s, board 120 s --> run_spec, own group --+
  |-- cleanup git 10/120 s ----> run_spec, own group --+-- deadline:
  |-- setup argv 600 s ------> run_setup, own group ---+   kill -PGID
  |                                                        (child and
  '-- Ctrl-C during fetch/board: handler kills the         grandchildren)
      live group, the verb dies by the signal
```

Every bounded child of the two verbs leads its own process group, so one
deadline kill reaches its grandchildren too.

## Goal

`greenbelay worktree start|finish` bound `git fetch` (60 s) and the board
(120 s), and the interrupt cleanup's git calls (10 s, 120 s), but on the
deadline `run_child` kills only the direct child: a grandchild (ssh under
fetch, a helper under the board) outlives the verb and may keep the output
pipes open. The setup argv (600 s) already kills its group (t63). After this
change every bounded child of the worktree verbs is killed with its whole
process group on its deadline. Invariant: a terminal Ctrl-C during fetch or
the board still stops the child and its descendants, and the verb still dies
by that signal.

## Non-goals

- No change to `run_setup` (already kills its group) or to the unbounded git
  calls (`run_in` with no limit), which stay in this process's group.
- No new timeout values. The one new output: on a signal while fetch or the
  board runs, the handler writes `greenbelay worktree: interrupted; stopped
  the running git or board` to stderr; with no bounded child live it writes
  nothing (the `idle` line is empty), as today. `finish` now catches SIGTERM
  and SIGHUP too, and still dies by the signal received.
- A descendant that leaves the group (`setsid`) is not reached.

## Approach

All in `crates/greenbelay-process/src/worktree.rs`:

- Fetch and board call one helper, `run_grouped(dir, program, args, limit)`,
  over `bounded_run::run_spec` with `own_group: true` (caps `usize::MAX`, so
  nothing is dropped; `GIT_TERMINAL_PROMPT=0` and the `GIT_SSH_COMMAND`
  BatchMode default when unset, as today). `run_spec` kills the child's group
  on the deadline and keeps the live group for its interrupt handler. The
  helper maps `RunError::Timeout` to code 124, so `fetch` keeps its
  `timed out after 60s` text and the board its miss, unchanged. Fetch and
  board run one after the other: `run_spec` remembers one live group.
- Because a child in its own group no longer gets the terminal's SIGINT,
  `start` and `finish` call `bounded_run::install_interrupt_handler` before
  their first fetch: a signal then kills the live group and the verb dies by
  that signal (with no live group, it dies by the signal as before). `start`'s
  own flag handler, installed before `git worktree add`, replaces it from
  there on, as now.
- The cleanup git calls (`cleanup_git_for`) go through `run_grouped` too:
  `run_spec` bounds the pipe reads by the same deadline after the leader
  exits (today `run_child` joins its readers with no deadline, so a
  grandchild holding a pipe hangs the cleanup) and kills the group on
  expiry. With no bounded caller left, `run_bounded` and the `Group` enum go,
  and `run_child` runs only unbounded calls in this process's group. Under
  `start`'s flag handler `run_spec`'s live-group record is unused.
- The comment "a grandchild may still hold the pipes" is updated: the group
  kill closes them.
- t66 edits the same file: whichever merges second rebases; `run_bounded`'s
  removal is this branch's last edit.

## Phases

- [x] Phase 1 — the change and its tests: `crates/greenbelay-process/src/worktree.rs`, `CHANGELOG.md`.

## Verification

Observed results (rebased on origin/main 5f5a1697):

- Unit tests in `worktree.rs` drive `run_grouped` (new, so they could not run
  on `origin/main`; the old runner's grandchild survival was the t65 report):
  `sh -c 'sleep 60 & echo $! > pid; wait'` with a 3 s limit gives exit 124 and
  the grandchild gone within 5 s; the leader-exits variant (`exit 0`, the
  grandchild holds the pipes) gives 124 in under 8 s and the grandchild gone;
  a finished command keeps its code and output. Pass.
- `cleanup_git_for` is not driven directly: the unit tests stand `sh` in
  through the same `run_grouped` helper.
- Integration tests in `tests/worktree.rs` (fake `git` on PATH sleeping on
  `fetch`, SIGINT to `start` then `finish`): each dies by SIGINT with the one
  stderr line and the grandchild gone. `cargo test --test worktree` passes.
- `cargo test -p greenbelay-process` passes.
- Real input: the built binary, `worktree start greenbelay zz-probe --branch
  zz/probe --dry-run` with `GREENBELAY_WORKTREE_FETCH_SECONDS=2` and a `git`
  that hangs on `fetch` with a grandchild: exit 3 after 2 s, `fetch failed
  (timed out after 2s)`, the grandchild gone, no worktree added.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: no output change)


## Full reviews (reference)

- **backend** (sonnet-5-5; r1 23k/28 s, r2 28k/7 s, delta 33k/12 s): r1 approve-with-changes: [high] invariant untested (SIGINT tests added); [medium] "no new output" wrong (line named); [medium] caps (usize::MAX); [medium] t66 overlap (rebase note); [low] one live group (stated); [low] red-first (stated). r2 approve-with-changes: [low] tui left-out reason stale (carried). Delta approve-with-changes: [low] Goal could name the pipe hang (carried); carried Non-goal: the board's own git helpers lead their own groups.
- **lang:rust** (sonnet-5-5; r1 26k/33 s, r2 29k/9 s): r1 approve-with-changes: handler lines, interrupt test, helper seam, Timeout→124, pid-file poll and extern kill, t66 note (all applied). r2 approve; [low] a board interrupt case would be cheap (carried).
- **tui** (sonnet-5-5; r1 16k/18 s, r2 19k/9 s): r1 approve-with-changes: lines named, timeout text kept, finish Ctrl-C outside a bounded call (empty idle), ANSI note rejected (already plain text). r2 approve-with-changes: [low] the stopped line ends in a newline, asserted byte for byte (carried).
- **unix** (sonnet-5-5; r1 20k/23 s, r2 23k/7 s): r1 approve-with-changes: line and SIGTERM/SIGHUP stated, finish SIGINT test, Timeout→124 test, setsid limit (all applied). r2 approve; [low] LINES is first-install-wins, so both verbs pass the same text; [low] no concurrent board and fetch (carried).
- **codex** (gpt, high effort, about 3 min): approve-with-changes: [high] cleanup `run_child` joins its pipe readers with no deadline after the leader exits (applied: cleanup through `run_grouped`, test with a leader that exits at once); [medium] the board's own bounded git helpers create their own groups, so a board kill does not reach them (carried).

<!-- panel: repos=greenbelay adds= reviewers=backend,language,tui,unix body-sha=3e1f9a024a1f -->
