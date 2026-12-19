---
status: done
branch: prog/follow-ups/t73-seats-brief-hung-stub-reaps-child
repos: [greenbelay]
adrs: []
ticket: greenbelay:follow-ups/t73-seats-brief-hung-stub-reaps-child
---
# seats brief: the hung stub leaves no `sleep`

## Goal

Answer whether the hang tests in `tests/plan_seats.rs` leave a child `sleep`
running after the deadline cuts the stub.

## Finding

Measured: yes. `run_bounded_for` runs with `own_group: false` (the child stays
in the runner's group so a signal to the foreground group reaches it), so a
deadline kills the direct child only. The stub is `#!/bin/sh` with `sleep 20`
as a non-final command, so the shell forks `sleep`; the shell dies, `sleep`
is re-parented to PID 1 and lives out its 20 s (seen: ppid 1, 5 s old after
the test ended).

## Phases

1. The two hang stubs `exec` their `sleep`, so the killed process is the
   sleeper itself and nothing outlives the test. `run_bounded_for` keeps
   killing the direct child only: the real greentopo is one process, and a
   new process group would stop Ctrl-C reaching it.

## Verification

`cargo test --test plan_seats`, then `pgrep -lf 'sleep 20'` should print nothing.
Seen before the change: one `sleep 20` with parent 1. Seen after: nothing.

## Code review

unix
