---
status: in-progress
branch: prog/follow-ups/t71-worktree-verbs-failure-detail-untested
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t71-worktree-verbs-failure-detail-untested
---
# worktree verbs: failure detail under a failing git

## Picture

```
tests/worktree.rs --PATH--> stub git --exec--> real git
                              | fetch         -> sleep  (start: timed out after 1s)
                              | worktree add  -> exit 128 (start: add refused)
                              | status --porcelain -> exit 128 (finish: cannot read)
greenbelay worktree --> exit, reason, JSON detail, stderr line
```

The stub fails one git call per test; every other call goes to the real git.

## Goal

Each of the three failure paths that t66 left untested, `start`'s fetch timeout, `start`'s `git worktree add` refusal and `finish`'s unreadable tree status, is driven through the real binary against a failing git, and its test asserts the exit code, `reason`, the exact JSON `detail` and the stderr line that carries it. Invariant: no exit code, reason or message text changes; the only production change is a test bound on the fetch.

## Non-goals

- No change to how a timed-out fetch is killed (the process-group kill is t65's).
- No integration test for `GitError::Unrunnable` / `NotRun`: spawning cannot fail for one git subcommand while the earlier ones succeed, so only breaking `PATH` or the cwd reaches it, and that fails an earlier call first. The unit test `git_error_text_is_the_old_string` keeps pinning their text.
- No new flag, exit code or wording.

## Code review

- greenbelay: backend, lang:rust (no ui or ops profile: no surface change)

## Phases

- [ ] Phase 1 — `crates/greenbelay-process/src/worktree.rs`: `fn fetch_seconds() -> u64`, `FETCH_SECONDS` (60) unless `GREENBELAY_WORKTREE_FETCH_SECONDS` parses as a `u64` above 0 (for tests, as `GREENBELAY_STOP_DEADLINE_MS` is); `fetch()` bounds by it and returns `GitError::FetchTimeout(<that value>)`, so the `detail` names the bound that applied. CHANGELOG `patch:` line naming the variable. `tests/worktree.rs`: a `stub_git(world, case)` helper writing an executable `sh` script into the world's directory that `exec`s the real git (absolute path resolved before `PATH` changes) for every call but its one case, and `World::run_with_path`; three tests, placed beside `an_unreachable_origin_exits_three`:
  - `a_fetch_past_its_bound_names_the_bound_in_detail`: `fetch` → `exec sleep 30`, bound 1 s; `start --json` exits 3, `reason` `fetch unavailable`, `detail` `timed out after 1s`, stderr holds `fetch failed (timed out after 1s)`, no worktree made. `finish` on a started tree gives the same exit, reason and detail.
  - `a_refused_worktree_add_carries_git_stderr_in_detail`: `worktree add` → prints `fatal: stub refused add` on stderr, exits 128; exit 2, `reason` `worktree add refused`, `detail` `fatal: stub refused add`, stderr holds `git worktree add refused: fatal: stub refused add`, no worktree and no branch.
  - `an_unreadable_tree_status_stops_finish_with_its_detail`: on a started, pushed tree, `status --porcelain` → prints `fatal: stub status` on stderr, exits 128; exit 1, `reason` `cannot read the tree status`, `detail` `git status --porcelain: fatal: stub status` (git's stderr arrives trimmed), stderr holds `cannot read the tree status (git status --porcelain: fatal: stub status); nothing was removed`, the tree is kept.

## Verification

- `cargo test --test worktree` and `cargo test -p greenbelay-process worktree` green (rnd mode skips the test gates at push, so they run here); `cargo clippy --all-targets`; the repository's pre-commit and push gates.
- Each new test fails when its stub case is removed (the path is not reached), checked once by hand.
