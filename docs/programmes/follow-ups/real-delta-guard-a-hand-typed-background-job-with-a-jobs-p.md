+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Guard a hand-typed background job with a jobs -p trap in the Bash tool

## Question

From relais follow-up nutty-moth (relais#1386). Four orphaned `yes` processes came from a hand-typed `trap 'kill $(jobs -p) 2>/dev/null' EXIT; for i in $(seq 4); do yes >/dev/null & done; ...` in the Bash tool: the trap does not fire when the tool's shell ends, so the jobs outlived the session. relais's fix covers only its own scripts (`scripts/under-load.sh`). Add a greenbelay guard for a hand-typed `yes &`, or a `trap` using `$(jobs -p)`, in the Bash tool.

## Look at

- greenbelay's Bash-tool hooks and their rule list.

## Answer looks like

A guard that refuses or warns on the pattern, with a test.

## Done when

- A Bash command with `yes ... &` or a `trap` over `$(jobs -p)` is flagged by the hook.
