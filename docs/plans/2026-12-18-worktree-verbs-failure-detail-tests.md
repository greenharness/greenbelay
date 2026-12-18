---
status: done
branch: prog/follow-ups/t71-worktree-verbs-failure-detail-untested
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t71-worktree-verbs-failure-detail-untested
plan-id: p-01MA4A0R9QSQ2VEV2V2SBJ1C4K
---
# worktree verbs: failure detail under a failing git

## Review panel

👉 **Decide:** none — approve if one test-only fetch bound is a fair price for four real-git failure tests.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5); codex not run.
**Changed by review:** stub matches full argv and prepends PATH; finish fetch gets its own test; ETXTBSY-safe stub write.
**Verdicts:** r1 four approve-with-changes; r2 two approve, two approve-with-changes; 4 carried; words 547 → 687 (×1.26); remove 0, merge 0.

## Picture

```
tests/worktree.rs --PATH--> stub git --exec--> real git
  stub fails one call:
    fetch              -> sleeps   start: timed out after 1s
    worktree add       -> exit 128 start: worktree add refused
    status --porcelain -> exit 128 finish: cannot read the tree status
greenbelay worktree --> exit, reason, JSON detail, stderr line
```

The stub fails one git call per test; every other call goes to the real git.

## Goal

Each of the three failure paths that t66 left untested, `start`'s fetch timeout, `start`'s `git worktree add` refusal and `finish`'s unreadable tree status, is driven through the real binary against a failing git, and its test asserts the exit code, `reason`, the exact JSON `detail` and the stderr line that carries it. Invariant: no exit code, reason or message text changes; the only production change is a test bound on the fetch.

## Non-goals

- No change to how a timed-out fetch is killed (the process-group kill is t65's).
- No integration test for `GitError::Unrunnable` / `NotRun`: a spawn cannot fail for one git call while earlier ones run; the unit test `git_error_text_is_the_old_string` pins their text.
- No new flag, exit code or wording.
- The tests must pass unchanged after t65; whichever merges second rebases the `fetch()` lines.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: no output or flag change, one test-only variable)

## Phases

- [x] Phase 1 — `crates/greenbelay-process/src/worktree.rs`: `fn fetch_seconds() -> u64`, `FETCH_SECONDS` (60) unless `GREENBELAY_WORKTREE_FETCH_SECONDS` parses as a `u64` above 0 (for tests, as `GREENBELAY_STOP_DEADLINE_MS` is; a malformed or zero value falls back to 60 on purpose; not in `--help`); `fetch()` bounds by it and returns `GitError::FetchTimeout(<that value>)`, so the `detail` names the bound that applied; a unit test shows that `0` and garbage fall back to 60. CHANGELOG `patch:` line naming the variable. `tests/worktree.rs`: a `stub_git(world, case)` helper writing an `sh` script into a per-World directory (temp name, closed, chmod 0755, renamed into place: no ETXTBSY under parallel tests) that `exec`s the real git (absolute path resolved before `PATH` changes) for every call but its one case, and `World::run_with_path` (sets `PATH` to `<stubdir>:<original PATH>`; the stub calls `sleep` by absolute path); four tests, placed beside `an_unreachable_origin_exits_three`:
  - `a_fetch_past_its_bound_names_the_bound_in_detail`: `fetch` → `exec sleep 30` (`exec` required: `run_child` kills only the direct child), bound 1 s; `start --json` exits 3, `reason` `fetch unavailable`, `detail` `timed out after 1s`, stderr holds `fetch failed (timed out after 1s)`, no worktree made, and the run ends within 10 s (the kill, not the sleep, ended it).
  - `a_finish_fetch_past_its_bound_names_the_bound_in_detail`: the same stub on a started tree; `finish --json` gives the same exit, reason and detail, and its stderr holds `fetch failed (timed out after 1s): the merged check would read stale refs; retry when origin answers`.
  - `a_refused_worktree_add_carries_git_stderr_in_detail`: `worktree add` → prints `fatal: stub refused add` on stderr, exits 128; exit 2, `reason` `worktree add refused`, `detail` `fatal: stub refused add`, stderr holds `git worktree add refused: fatal: stub refused add`, no worktree and no branch.
  - `an_unreadable_tree_status_stops_finish_with_its_detail`: on a started, pushed tree, `status --porcelain` (matched on the full argv, so `start`'s `status --short` passes through) → prints `fatal: stub status` on stderr, exits 128; exit 1, `reason` `cannot read the tree status`, `detail` `git status --porcelain: fatal: stub status` (git's stderr arrives trimmed), stderr holds `cannot read the tree status (git status --porcelain: fatal: stub status); nothing was removed`, the tree is kept.

## Verification

- `cargo test --test worktree` and `cargo test -p greenbelay-process worktree` green (rnd mode skips the test gates at push, so they run here); `cargo clippy --all-targets`; the repository's pre-commit and push gates.
- `GREENBELAY_WORKTREE_FETCH_SECONDS=1` with the fetch stub → exit 3, `detail` `timed out after 1s`; a unit test shows unset, `0` and `abc` give 60.
- Each new test fails when its stub case is removed (the path is not reached), checked once by hand.


## Observed results

- `cargo test --test worktree`: 33 passed, the four new tests included; each fetch-timeout test ends in about a second.
- `cargo test -p greenbelay-process --lib worktree`: passed, `a_fetch_bound_that_is_not_a_positive_number_is_the_default` included (unset, `0`, `abc`, `-1` give 60; `1` gives 1).
- With every stub case disabled (pattern made unmatchable), all four new tests fail; restored, they pass.
- `cargo clippy --all-targets -D warnings` clean; pre-commit gates passed.

## Implementation review

- implementation-review: round 1 approve-with-changes (tick Phase 1, rename `value`); delta approve.
- backend: round 1 approve-with-changes (say why the binary reads the test bound); delta approve.
- lang:rust: round 1 approve-with-changes (same, `join_paths` for PATH, rename); delta approve.
- unix: approve, delta approve.

## Full reviews (reference)

- backend: r1 approve-with-changes (stub argv match, PATH prepend, separate finish test, t65 note, verification checks, code-review line; 19k, 25 s); r2 approve-with-changes, carried: say the stub is installed after the setup `start` (26k, 12 s).
- lang:rust: r1 approve-with-changes (argv match, PATH, exec + elapsed bound, fallback unit test, t65; 19k, 21 s); r2 approve, carried: `sleep` resolves through PATH, not an absolute path (22k, 7 s).
- tui: r1 approve-with-changes (finish stderr line, fallback stated, argv match, JSON-only stdout; 14k, 17 s); r2 approve, carried: CHANGELOG calls it a test bound (18k, 6 s).
- unix: r1 approve-with-changes (ETXTBSY, exec required, fallback comment, 124 note, trimmed stderr; 15k, 19 s); r2 approve-with-changes, carried: test a pure parser, no `set_var` (19k, 12 s).
- codex: not run (ticket session).

<!-- panel: repos=greenbelay reviewers=backend,rust,tui,unix body-sha=027669ca34b4 -->
