+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Keep the work-overlap peer-plan test steady under heavy load

## Question

From t100 (PR #622). `work_overlap_names_the_plan_of_a_peer_on_master_beside_main` (`tests/hook.rs`) failed on 2026-12-22 with a load average near 500, when the `hook` tests took 1,358 s: the advice came back without the peer's plan. It passes when run alone. Find why the plan is missing under load and make the test, or the lookup, steady.

## Look at

- `tests/hook.rs` (`work_overlap_names_the_plan_of_a_peer_on_master_beside_main`)
- the work-overlap plan lookup and its time limit, the t100 session's first guess (not confirmed)

## Answer looks like

The cause is named, with evidence from a run under load. The test passes under load, or the advice says the plan lookup ran out of time instead of omitting the plan without a word. `cargo test --workspace` passes.
