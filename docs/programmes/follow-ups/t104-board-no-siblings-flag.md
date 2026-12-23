+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Let `greenbelay board` skip the sibling plan scan

## Question

From greengate f93 (greengate#834). `greenbelay board --repo greengate --json` took 50 s and 64 s on a loaded host (greenbelay 6.37.0), and most of it is `sibling_plans` in `crates/greenbelay-process/src/board.rs`: it scans every other repository under the plan root (76 of them) for plans that name the repository, one git process at a time. Without that scan the board took 8 to 11 s, with identical worktree rows. The worktree sweep's claim check reads only worktree rows and times out at 30 s.

Add a `board` flag that skips the sibling scan (proposed name: `--no-siblings`), keeping every other row as it is, and release it. The sweep starts passing it in greenharness/skills t31, which waits for that release.

## Look at

- `sibling_plans` and the `board` argument parsing in `crates/greenbelay-process/src/board.rs`.
- greengate `docs/programmes/follow-ups/f93-board-timeout-in-worktree-sweep-claim.md`, its Resolution (timings and trace).

## Answer looks like

A merged PR adding the flag, with a test showing that the flag drops the sibling rows and leaves the worktree rows unchanged, and the greenbelay release that carries it, named by version.
